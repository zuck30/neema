use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use tauri::http::header;
use tauri::http::{Request, Response, StatusCode};
use tauri::{Manager, Runtime};

use crate::error::AppError;
use crate::paths::resolve_existing_in_root;
use crate::state::AppState;
use crate::wallpaper::resolve_wallpaper_asset;

/// Custom protocol used by the webview to load previewable assets.
pub const SCHEME: &str = "neema-asset";

/// Maximum bytes returned for one request.
const MAX_RESPONSE_BYTES: u64 = 64 * 1024 * 1024;

/// Return the mime type for previewable image, video, and audio files.
pub fn mime_for_path(path: &Path) -> Option<&'static str> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    let mime = match extension.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "bmp" => "image/bmp",
        "avif" => "image/avif",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "ogv" => "video/ogg",
        "mkv" => "video/x-matroska",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" | "oga" => "audio/ogg",
        "m4a" => "audio/mp4",
        "aac" => "audio/aac",
        "flac" => "audio/flac",
        _ => return None,
    };
    Some(mime)
}

/// Decode the percent-encoded path portion of a custom protocol URL.
pub fn decode_asset_path(uri_path: &str) -> PathBuf {
    let encoded = uri_path.strip_prefix('/').unwrap_or(uri_path);
    let decoded = percent_encoding::percent_decode_str(encoded).decode_utf8_lossy();
    PathBuf::from(decoded.as_ref())
}

enum ByteRange {
    Partial(u64, u64),
    Unsatisfiable,
}

fn parse_range(value: &str, length: u64) -> ByteRange {
    let Some(spec) = value.trim().strip_prefix("bytes=") else {
        return ByteRange::Unsatisfiable;
    };
    let spec = spec.split(',').next().unwrap_or(spec).trim();
    let Some((start_text, end_text)) = spec.split_once('-') else {
        return ByteRange::Unsatisfiable;
    };
    if length == 0 {
        return ByteRange::Unsatisfiable;
    }
    if start_text.is_empty() {
        let Ok(suffix) = end_text.parse::<u64>() else {
            return ByteRange::Unsatisfiable;
        };
        if suffix == 0 {
            return ByteRange::Unsatisfiable;
        }
        let start = length.saturating_sub(suffix);
        return ByteRange::Partial(start, length - 1);
    }
    let Ok(start) = start_text.parse::<u64>() else {
        return ByteRange::Unsatisfiable;
    };
    if start >= length {
        return ByteRange::Unsatisfiable;
    }
    let end = if end_text.is_empty() {
        length - 1
    } else {
        let Ok(end) = end_text.parse::<u64>() else {
            return ByteRange::Unsatisfiable;
        };
        end.min(length - 1)
    };
    if end < start {
        return ByteRange::Unsatisfiable;
    }
    ByteRange::Partial(start, end)
}

fn base_headers(builder: tauri::http::response::Builder) -> tauri::http::response::Builder {
    builder
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CACHE_CONTROL, "no-store")
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
}

fn error_response(status: StatusCode, message: &str) -> Response<Vec<u8>> {
    base_headers(Response::builder().status(status))
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(message.as_bytes().to_vec())
        .unwrap_or_else(|_| Response::new(Vec::new()))
}

/// Serve a previewable asset from the wallpaper cache or the currently opened root.
pub fn serve<R: Runtime>(
    app: &tauri::AppHandle<R>,
    request: &Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    let target = decode_asset_path(request.uri().path());
    if let Some(canonical) = resolve_wallpaper_asset(app, &target) {
        return serve_canonical(&canonical, request);
    }
    let state = app.state::<AppState>();
    let Ok(root) = state.root() else {
        return error_response(StatusCode::FORBIDDEN, "no folder is open");
    };
    let canonical = match resolve_existing_in_root(&root, &target) {
        Ok(path) => path,
        Err(AppError::OutsideFolder) => {
            return error_response(StatusCode::FORBIDDEN, "asset is outside the opened folder");
        }
        Err(_) => return error_response(StatusCode::NOT_FOUND, "asset not found"),
    };
    serve_canonical(&canonical, request)
}

fn serve_canonical(canonical: &Path, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let Some(mime) = mime_for_path(canonical) else {
        return error_response(StatusCode::UNSUPPORTED_MEDIA_TYPE, "unsupported asset type");
    };
    let metadata = match std::fs::metadata(canonical) {
        Ok(metadata) if metadata.is_file() => metadata,
        _ => return error_response(StatusCode::NOT_FOUND, "asset not found"),
    };
    let length = metadata.len();
    let range_header = request
        .headers()
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok());
    let (status, start, end) = match range_header {
        Some(header_value) => match parse_range(header_value, length) {
            ByteRange::Partial(start, end) => {
                if end - start + 1 > MAX_RESPONSE_BYTES {
                    (
                        StatusCode::PARTIAL_CONTENT,
                        start,
                        start + MAX_RESPONSE_BYTES - 1,
                    )
                } else {
                    (StatusCode::PARTIAL_CONTENT, start, end)
                }
            }
            ByteRange::Unsatisfiable => {
                return base_headers(Response::builder().status(StatusCode::RANGE_NOT_SATISFIABLE))
                    .header(header::CONTENT_RANGE, format!("bytes */{length}"))
                    .body(Vec::new())
                    .unwrap_or_else(|_| Response::new(Vec::new()));
            }
        },
        None => {
            if length > MAX_RESPONSE_BYTES {
                return error_response(
                    StatusCode::PAYLOAD_TOO_LARGE,
                    "asset is too large to preview",
                );
            }
            (StatusCode::OK, 0, length.saturating_sub(1))
        }
    };
    let byte_count = if length == 0 { 0 } else { end - start + 1 };
    let mut file = match File::open(canonical) {
        Ok(file) => file,
        Err(_) => return error_response(StatusCode::NOT_FOUND, "asset not found"),
    };
    if start > 0 && file.seek(SeekFrom::Start(start)).is_err() {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, "could not read asset");
    }
    let mut buffer = vec![0_u8; byte_count as usize];
    if byte_count > 0 && file.read_exact(&mut buffer).is_err() {
        return error_response(StatusCode::INTERNAL_SERVER_ERROR, "could not read asset");
    }
    let mut builder =
        base_headers(Response::builder().status(status)).header(header::CONTENT_TYPE, mime);
    if status == StatusCode::PARTIAL_CONTENT {
        builder = builder.header(
            header::CONTENT_RANGE,
            format!("bytes {start}-{end}/{length}"),
        );
    }
    builder
        .header(header::CONTENT_LENGTH, byte_count)
        .body(buffer)
        .unwrap_or_else(|_| error_response(StatusCode::INTERNAL_SERVER_ERROR, "asset failed"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_previewable_mime_types() {
        assert_eq!(mime_for_path(Path::new("a.PNG")), Some("image/png"));
        assert_eq!(mime_for_path(Path::new("clip.mp4")), Some("video/mp4"));
        assert_eq!(mime_for_path(Path::new("song.mp3")), Some("audio/mpeg"));
        assert_eq!(mime_for_path(Path::new("notes.txt")), None);
    }

    #[test]
    fn parses_ranges() {
        assert!(matches!(
            parse_range("bytes=0-99", 1000),
            ByteRange::Partial(0, 99)
        ));
        assert!(matches!(
            parse_range("bytes=100-", 1000),
            ByteRange::Partial(100, 999)
        ));
        assert!(matches!(
            parse_range("bytes=-50", 1000),
            ByteRange::Partial(950, 999)
        ));
        assert!(matches!(
            parse_range("bytes=2000-", 1000),
            ByteRange::Unsatisfiable
        ));
        assert!(matches!(
            parse_range("bytes=50-10", 1000),
            ByteRange::Unsatisfiable
        ));
    }

    #[test]
    fn decodes_encoded_absolute_paths() {
        let decoded = decode_asset_path("/%2FUsers%2Fsheldon%2Fmy%20file.png");
        assert_eq!(decoded, PathBuf::from("/Users/sheldon/my file.png"));
    }
}
