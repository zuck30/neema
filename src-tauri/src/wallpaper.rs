use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime};

use crate::assets::mime_for_path;
use crate::error::AppError;
use crate::paths::path_to_string;

pub const WALLPAPER_DIR_NAME: &str = "wallpapers";
const METADATA_FILE: &str = "wallpaper.json";
pub const MAX_WALLPAPER_BYTES: u64 = 64 * 1024 * 1024;
pub const WALLPAPER_EXTENSIONS: &[&str] =
    &["png", "jpg", "jpeg", "webp", "gif", "bmp", "avif", "svg"];

/// Active or newly selected wallpaper stored inside the app config directory.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WallpaperInfo {
    pub path: String,
    pub name: String,
    pub version: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct WallpaperMeta {
    #[serde(default)]
    active: Option<String>,
    #[serde(default)]
    name: String,
}

pub fn wallpaper_dir<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, AppError> {
    let config = app.path().app_config_dir().map_err(|error| {
        tracing::warn!(%error, "could not resolve app config directory");
        AppError::ConfigFailed
    })?;
    Ok(config.join(WALLPAPER_DIR_NAME))
}

fn is_supported_wallpaper_path(path: &Path) -> bool {
    mime_for_path(path).is_some_and(|mime| mime.starts_with("image/"))
}

fn safe_file_name(name: &str) -> Option<&str> {
    if name.is_empty() || name == "." || name == ".." {
        return None;
    }
    if name.contains('/') || name.contains('\\') {
        return None;
    }
    Some(name)
}

fn file_version(path: &Path) -> u64 {
    fs::metadata(path)
        .ok()
        .and_then(|metadata| metadata.modified().ok())
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

fn info_for(dir: &Path, file_name: &str, display_name: &str) -> Option<WallpaperInfo> {
    let safe = safe_file_name(file_name)?;
    let path = dir.join(safe);
    let metadata = fs::metadata(&path).ok()?;
    if !metadata.is_file() || !is_supported_wallpaper_path(&path) {
        return None;
    }
    let path = path_to_string(&path).ok()?;
    let name = if display_name.trim().is_empty() {
        safe.to_owned()
    } else {
        display_name.to_owned()
    };
    Some(WallpaperInfo {
        version: file_version(Path::new(&path)),
        path,
        name,
    })
}

fn read_meta(dir: &Path) -> WallpaperMeta {
    fs::read_to_string(dir.join(METADATA_FILE))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn write_meta(dir: &Path, meta: &WallpaperMeta) -> Result<(), AppError> {
    fs::create_dir_all(dir).map_err(|error| AppError::from_io(error, "create wallpaper dir"))?;
    let json = serde_json::to_string_pretty(meta).map_err(|error| {
        tracing::warn!(%error, "could not serialize wallpaper metadata");
        AppError::ConfigFailed
    })?;
    fs::write(dir.join(METADATA_FILE), json)
        .map_err(|error| AppError::from_io(error, "write wallpaper metadata"))
}

fn unique_file_name(dir: &Path, extension: &str) -> String {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let mut candidate = format!("wallpaper-{stamp}.{extension}");
    let mut suffix = 1_u64;
    while dir.join(&candidate).exists() {
        candidate = format!("wallpaper-{stamp}-{suffix}.{extension}");
        suffix = suffix.saturating_add(1);
    }
    candidate
}

/// Copy a user picked image into the app's wallpaper cache without making it active yet.
pub fn copy_into_wallpapers(dir: &Path, source: &Path) -> Result<WallpaperInfo, AppError> {
    let metadata =
        fs::metadata(source).map_err(|error| AppError::from_io(error, "read wallpaper"))?;
    if !metadata.is_file() {
        return Err(AppError::NotFound);
    }
    if !is_supported_wallpaper_path(source) {
        return Err(AppError::UnsupportedImage);
    }
    if metadata.len() > MAX_WALLPAPER_BYTES {
        return Err(AppError::ImageTooLarge);
    }
    let extension = source
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .filter(|extension| !extension.is_empty())
        .ok_or(AppError::UnsupportedImage)?;
    fs::create_dir_all(dir).map_err(|error| AppError::from_io(error, "create wallpaper dir"))?;
    let file_name = unique_file_name(dir, &extension);
    let target = dir.join(&file_name);
    if let Err(error) = fs::copy(source, &target) {
        let _ = fs::remove_file(&target);
        return Err(AppError::from_io(error, "copy wallpaper"));
    }
    let display_name = source
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(&file_name)
        .to_owned();
    info_for(dir, &file_name, &display_name).ok_or(AppError::Internal)
}

pub fn load_wallpaper_in(dir: &Path) -> Option<WallpaperInfo> {
    let meta = read_meta(dir);
    let active = meta.active.as_deref()?;
    info_for(dir, active, &meta.name)
}

pub fn cleanup_unreferenced_in(dir: &Path) -> Result<(), AppError> {
    let meta = read_meta(dir);
    let active = meta
        .active
        .as_deref()
        .filter(|name| safe_file_name(name).is_some());
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(AppError::from_io(error, "read wallpaper dir")),
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name == METADATA_FILE || Some(name) == active {
            continue;
        }
        match entry.file_type() {
            Ok(file_type) if file_type.is_dir() => {
                let _ = fs::remove_dir_all(&path);
            }
            _ => {
                let _ = fs::remove_file(&path);
            }
        }
    }
    Ok(())
}

/// Make a previously copied wallpaper active, or clear it when `selected_path` is None.
pub fn commit_wallpaper_in(
    dir: &Path,
    selected_path: Option<&Path>,
    selected_name: Option<&str>,
) -> Result<Option<WallpaperInfo>, AppError> {
    let Some(selected_path) = selected_path else {
        write_meta(dir, &WallpaperMeta::default())?;
        cleanup_unreferenced_in(dir)?;
        return Ok(None);
    };
    let canonical_dir = dir
        .canonicalize()
        .map_err(|error| AppError::from_io(error, "canonicalize wallpaper dir"))?;
    let canonical_path = selected_path
        .canonicalize()
        .map_err(|error| AppError::from_io(error, "canonicalize wallpaper"))?;
    if !canonical_path.starts_with(&canonical_dir) {
        return Err(AppError::OutsideFolder);
    }
    if !is_supported_wallpaper_path(&canonical_path) {
        return Err(AppError::UnsupportedImage);
    }
    let file_name = canonical_path
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(safe_file_name)
        .ok_or(AppError::InvalidPath)?
        .to_owned();
    let name = selected_name
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or(&file_name)
        .to_owned();
    write_meta(
        dir,
        &WallpaperMeta {
            active: Some(file_name),
            name,
        },
    )?;
    cleanup_unreferenced_in(dir)?;
    Ok(Some(load_wallpaper_in(dir).ok_or(AppError::Internal)?))
}

/// Resolve a request for the `neema-asset` protocol against the app's wallpaper cache.
pub fn resolve_wallpaper_asset<R: Runtime>(
    app: &AppHandle<R>,
    requested: &Path,
) -> Option<PathBuf> {
    let dir = wallpaper_dir(app).ok()?;
    let canonical_dir = dir.canonicalize().ok()?;
    let canonical = requested.canonicalize().ok()?;
    if !canonical.starts_with(&canonical_dir) || !canonical.is_file() {
        return None;
    }
    if !is_supported_wallpaper_path(&canonical) {
        return None;
    }
    Some(canonical)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(label: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "neema-wallpaper-{label}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn write_sample(path: &Path, bytes: &[u8]) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent");
        }
        fs::write(path, bytes).expect("write sample");
    }

    #[test]
    fn copies_selects_and_cleans_up_wallpapers() {
        let root = temp_dir("commit");
        let source_a = root.join("source-a.png");
        let source_b = root.join("source-b.jpg");
        write_sample(&source_a, b"png-a");
        write_sample(&source_b, b"jpg-b");
        let cache = root.join("cache");

        let first = copy_into_wallpapers(&cache, &source_a).expect("copy first");
        assert_eq!(first.name, "source-a.png");
        assert!(Path::new(&first.path).is_file());
        assert!(load_wallpaper_in(&cache).is_none());

        let committed =
            commit_wallpaper_in(&cache, Some(Path::new(&first.path)), Some(&first.name))
                .expect("commit first")
                .expect("active wallpaper");
        assert_eq!(committed.name, "source-a.png");
        assert_eq!(
            load_wallpaper_in(&cache).map(|info| info.path),
            Some(first.path.clone())
        );

        let second = copy_into_wallpapers(&cache, &source_b).expect("copy second");
        assert!(Path::new(&first.path).is_file());
        let committed =
            commit_wallpaper_in(&cache, Some(Path::new(&second.path)), Some(&second.name))
                .expect("commit second")
                .expect("active wallpaper");
        assert_eq!(committed.name, "source-b.jpg");
        assert!(!Path::new(&first.path).exists());
        assert!(Path::new(&second.path).is_file());

        assert!(commit_wallpaper_in(&cache, None, None)
            .expect("clear")
            .is_none());
        assert!(load_wallpaper_in(&cache).is_none());
        assert!(!Path::new(&second.path).exists());

        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn rejects_unsupported_files_and_paths_outside_the_cache() {
        let root = temp_dir("reject");
        let cache = root.join("cache");
        let text = root.join("notes.txt");
        write_sample(&text, b"hello");
        assert_eq!(
            copy_into_wallpapers(&cache, &text).map_err(|error| error.code().to_owned()),
            Err("unsupported_image".to_owned())
        );

        let outside = root.join("outside.png");
        write_sample(&outside, b"outside");
        fs::create_dir_all(&cache).expect("create cache");
        assert!(commit_wallpaper_in(&cache, Some(&outside), Some("outside.png")).is_err());

        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn discarding_new_selection_keeps_the_active_wallpaper() {
        let root = temp_dir("discard");
        let cache = root.join("cache");
        let source_a = root.join("a.png");
        let source_b = root.join("b.png");
        write_sample(&source_a, b"a");
        write_sample(&source_b, b"b");

        let first = copy_into_wallpapers(&cache, &source_a).expect("copy first");
        commit_wallpaper_in(&cache, Some(Path::new(&first.path)), Some(&first.name))
            .expect("commit first");
        let candidate = copy_into_wallpapers(&cache, &source_b).expect("copy candidate");
        cleanup_unreferenced_in(&cache).expect("cleanup");

        assert!(!Path::new(&candidate.path).exists());
        assert!(Path::new(&first.path).is_file());
        assert_eq!(
            load_wallpaper_in(&cache).map(|info| info.path),
            Some(first.path.clone())
        );

        fs::remove_dir_all(root).ok();
    }
}
