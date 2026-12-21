use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::paths::path_to_string;
use crate::tree::is_ignored_dir;

/// Files larger than this are skipped while searching.
const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;
/// Stop after this many matching files so one search cannot flood the ui.
const MAX_FILES: usize = 200;
/// Stop after this many matches.
const MAX_MATCHES: usize = 2000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchMatch {
    pub line: u32,
    pub column: u32,
    /// Byte range of the match in the file.
    pub start: usize,
    pub end: usize,
    /// The matching line with trailing whitespace trimmed.
    pub preview: String,
    /// Byte range of the match inside `preview`.
    pub preview_start: usize,
    pub preview_end: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileMatches {
    pub path: String,
    pub matches: Vec<SearchMatch>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchResult {
    pub files: Vec<FileMatches>,
    pub total_matches: usize,
    pub truncated: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplaceResult {
    pub files_changed: usize,
    pub replacements: usize,
    pub changed_paths: Vec<String>,
}

/// Case-sensitive search only when the query contains an uppercase letter.
pub fn smart_case(query: &str) -> bool {
    query.chars().any(char::is_uppercase)
}

fn chars_eq_ignore_case(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

/// Byte ranges of every occurrence of `query` in `content`, left to right.
pub fn find_ranges(content: &str, query: &str, match_case: bool) -> Vec<(usize, usize)> {
    if query.is_empty() {
        return Vec::new();
    }
    if match_case {
        return content
            .match_indices(query)
            .map(|(start, found)| (start, start + found.len()))
            .collect();
    }
    let query_chars: Vec<char> = query.chars().collect();
    let chars: Vec<(usize, char)> = content.char_indices().collect();
    let mut ranges = Vec::new();
    let mut index = 0;
    while index + query_chars.len() <= chars.len() {
        let is_match = query_chars
            .iter()
            .zip(&chars[index..index + query_chars.len()])
            .all(|(query, (_, found))| chars_eq_ignore_case(*query, *found));
        if is_match {
            let start = chars[index].0;
            let end = chars
                .get(index + query_chars.len())
                .map(|(offset, _)| *offset)
                .unwrap_or(content.len());
            ranges.push((start, end));
            index += query_chars.len();
        } else {
            index += 1;
        }
    }
    ranges
}

/// Walk `root`, skipping the folders the explorer hides, and collect matches.
pub fn search_in_root(
    root: &Path,
    query: &str,
    match_case: bool,
) -> Result<SearchResult, AppError> {
    if query.is_empty() {
        return Ok(SearchResult::default());
    }
    let root = root
        .canonicalize()
        .map_err(|error| AppError::from_io(error, "canonicalize search root"))?;
    let mut result = SearchResult::default();
    for path in collect_files(&root) {
        let Some(file) = search_file(&path, query, match_case) else {
            continue;
        };
        result.total_matches += file.matches.len();
        result.files.push(file);
        if result.files.len() >= MAX_FILES || result.total_matches >= MAX_MATCHES {
            result.truncated = true;
            break;
        }
    }
    Ok(result)
}

/// Replace every match under `root` on disk and report what changed.
pub fn replace_in_root(
    root: &Path,
    query: &str,
    replacement: &str,
    match_case: bool,
) -> Result<ReplaceResult, AppError> {
    if query.is_empty() {
        return Ok(ReplaceResult::default());
    }
    let root = root
        .canonicalize()
        .map_err(|error| AppError::from_io(error, "canonicalize replace root"))?;
    let mut result = ReplaceResult::default();
    for path in collect_files(&root) {
        let Some(content) = read_text_file(&path) else {
            continue;
        };
        let ranges = find_ranges(&content, query, match_case);
        if ranges.is_empty() {
            continue;
        }
        let updated = replace_ranges(&content, &ranges, replacement);
        if fs::write(&path, updated).is_err() {
            continue;
        }
        result.files_changed += 1;
        result.replacements += ranges.len();
        if let Ok(path_string) = path_to_string(&path) {
            result.changed_paths.push(path_string);
        }
    }
    Ok(result)
}

/// Every file under `root` that the explorer would show, sorted by path.
fn collect_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(read_dir) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in read_dir.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            // Hidden entries and symlinks are skipped, just like the explorer.
            if name.starts_with('.') || file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                if !is_ignored_dir(name, true) {
                    stack.push(entry.path());
                }
            } else if file_type.is_file() {
                files.push(entry.path());
            }
        }
    }
    files.sort();
    files
}

/// Read a file that is small enough and looks like text.
fn read_text_file(path: &Path) -> Option<String> {
    let metadata = fs::metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > MAX_FILE_BYTES {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    // A nul byte is the cheapest binary-file signal.
    if bytes.contains(&0) {
        return None;
    }
    String::from_utf8(bytes).ok()
}

fn replace_ranges(content: &str, ranges: &[(usize, usize)], replacement: &str) -> String {
    let mut updated = content.to_owned();
    for &(start, end) in ranges.iter().rev() {
        if start <= end && end <= updated.len() {
            updated.replace_range(start..end, replacement);
        }
    }
    updated
}

fn search_file(path: &Path, query: &str, match_case: bool) -> Option<FileMatches> {
    let content = read_text_file(path)?;
    let ranges = find_ranges(&content, query, match_case);
    if ranges.is_empty() {
        return None;
    }
    let path = path_to_string(path).ok()?;
    let matches = ranges
        .into_iter()
        .map(|(start, end)| {
            let line_start = content[..start].rfind('\n').map_or(0, |index| index + 1);
            let line = content[..start].matches('\n').count() as u32 + 1;
            let column = content[line_start..start].chars().count() as u32 + 1;
            let line_end = content[start..]
                .find('\n')
                .map_or(content.len(), |index| start + index);
            let preview = content[line_start..line_end].trim_end().to_owned();
            let preview_start = (start - line_start).min(preview.len());
            let preview_end = (end - line_start).clamp(preview_start, preview.len());
            SearchMatch {
                line,
                column,
                start,
                end,
                preview,
                preview_start,
                preview_end,
            }
        })
        .collect();
    Some(FileMatches { path, matches })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_ID: AtomicU64 = AtomicU64::new(1);

    fn temp_dir(label: &str) -> PathBuf {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("neema-search-{label}-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir.canonicalize().unwrap_or(dir)
    }

    #[test]
    fn ranges_follow_smart_case() {
        let content = "let Foo = foo;";
        assert_eq!(find_ranges(content, "foo", true), vec![(10, 13)]);
        assert_eq!(find_ranges(content, "foo", false), vec![(4, 7), (10, 13)]);
        assert!(find_ranges(content, "", false).is_empty());
    }

    #[test]
    fn searches_files_and_skips_noise() {
        let dir = temp_dir("hit");
        fs::create_dir(dir.join("src")).expect("src dir");
        fs::create_dir(dir.join("node_modules")).expect("noise dir");
        fs::write(
            dir.join("src/main.rs"),
            "fn main() {\n    run();\n}\nrun();\n",
        )
        .expect("write source");
        fs::write(dir.join("node_modules/dep.js"), "run();").expect("write dep");
        fs::write(dir.join(".hidden"), "run();").expect("write hidden");
        fs::write(dir.join("binary.bin"), b"run();\0").expect("write binary");

        let result = search_in_root(&dir, "run", false).expect("search");
        assert_eq!(result.files.len(), 1, "only src/main.rs should match");
        assert_eq!(
            result.files[0].path,
            path_to_string(&dir.join("src/main.rs")).unwrap()
        );
        assert_eq!(result.total_matches, 2);
        assert!(!result.truncated);
        let first = &result.files[0].matches[0];
        assert_eq!(first.line, 2);
        assert_eq!(first.column, 5);
        assert_eq!(
            &first.preview[first.preview_start..first.preview_end],
            "run"
        );
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn reports_line_previews_with_match_offsets() {
        let dir = temp_dir("preview");
        let mut file = File::create(dir.join("notes.md")).expect("file");
        writeln!(file, "# Notes").expect("header");
        writeln!(file, "The Run command   ").expect("line");
        drop(file);

        let result = search_in_root(&dir, "run", false).expect("search");
        let hit = &result.files[0].matches[0];
        assert_eq!(hit.line, 2);
        assert_eq!(hit.preview, "The Run command");
        assert_eq!(&hit.preview[hit.preview_start..hit.preview_end], "Run");
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn replaces_matches_on_disk_and_skips_noise() {
        let dir = temp_dir("replace");
        fs::create_dir(dir.join("src")).expect("src dir");
        fs::create_dir(dir.join("node_modules")).expect("noise dir");
        fs::write(dir.join("src/main.rs"), "run();\nrun();\n").expect("source");
        fs::write(dir.join("node_modules/dep.js"), "run();").expect("dep");

        let result = replace_in_root(&dir, "run", "go", false).expect("replace");
        assert_eq!(result.replacements, 2);
        assert_eq!(result.files_changed, 1);
        assert_eq!(
            fs::read_to_string(dir.join("src/main.rs")).expect("read source"),
            "go();\ngo();\n"
        );
        assert_eq!(
            fs::read_to_string(dir.join("node_modules/dep.js")).expect("read dep"),
            "run();"
        );
        fs::remove_dir_all(dir).ok();
    }
}
