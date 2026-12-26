use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::paths::{canonical_root, path_to_string};
use crate::tree::is_ignored_dir;

/// Maximum number of directory entries inspected by one indexing request.
const MAX_SCANNED_ENTRIES: usize = 20_000;
/// Maximum number of file paths sent to the frontend.
const MAX_FILES: usize = 4_000;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceFileList {
    /// Absolute paths, sorted lexicographically, for direct use by file commands.
    pub files: Vec<String>,
    /// Number of directory entries inspected, including entries that were skipped.
    pub scanned: usize,
    /// True when either work limit prevented a complete index.
    pub truncated: bool,
}

/// Build an index only when requested. This does not retain state or start a watcher.
pub fn list_files_in_root(root: &Path) -> Result<WorkspaceFileList, AppError> {
    let root = canonical_root(root)?;
    Ok(collect_files(&root, MAX_SCANNED_ENTRIES, MAX_FILES))
}

fn collect_files(root: &Path, max_scanned: usize, max_files: usize) -> WorkspaceFileList {
    let mut result = WorkspaceFileList::default();
    let mut pending = vec![root.to_path_buf()];

    'walk: while let Some(dir) = pending.pop() {
        // Check every directory before opening it. Besides rejecting hand-built
        // paths, this limits the damage if a directory changes during traversal.
        let Ok(canonical_dir) = dir.canonicalize() else {
            continue;
        };
        if !canonical_dir.starts_with(root) || !canonical_dir.is_dir() {
            continue;
        }
        let Ok(read_dir) = fs::read_dir(&canonical_dir) else {
            continue;
        };

        for entry in read_dir {
            if result.scanned >= max_scanned {
                result.truncated = true;
                break 'walk;
            }
            result.scanned += 1;

            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    tracing::debug!(%error, "skipping unreadable file index entry");
                    continue;
                }
            };
            let file_type = match entry.file_type() {
                Ok(file_type) => file_type,
                Err(error) => {
                    tracing::debug!(%error, "skipping file index entry without a file type");
                    continue;
                }
            };
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };

            // Match the content search traversal: hidden entries and all links
            // are omitted, and noisy directories are never descended into.
            if name.starts_with('.') || file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                if !is_ignored_dir(name, true) {
                    pending.push(entry.path());
                }
            } else if file_type.is_file() {
                if result.files.len() >= max_files {
                    result.truncated = true;
                    break 'walk;
                }
                if let Ok(path) = path_to_string(&entry.path()) {
                    result.files.push(path);
                }
            }
        }
    }

    result.files.sort();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_ID: AtomicU64 = AtomicU64::new(1);

    fn temp_dir(label: &str) -> PathBuf {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "neema-file-index-{label}-{}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir.canonicalize().unwrap_or(dir)
    }

    fn paths(root: &Path, relative: &[&str]) -> Vec<String> {
        relative
            .iter()
            .map(|path| path_to_string(&root.join(path)).expect("unicode path"))
            .collect()
    }

    #[test]
    fn recursively_lists_sorted_absolute_files_and_filters_noise() {
        let root = temp_dir("filter");
        fs::create_dir_all(root.join("src/nested")).expect("source dirs");
        fs::create_dir(root.join("node_modules")).expect("noise dir");
        fs::create_dir(root.join(".git")).expect("git dir");
        fs::write(root.join("src/main.rs"), "fn main() {}\n").expect("source");
        fs::write(root.join("src/nested/mod.rs"), "// module\n").expect("module");
        fs::write(root.join("README.md"), "# test\n").expect("readme");
        fs::write(root.join(".env"), "secret=true\n").expect("hidden file");
        fs::write(root.join("node_modules/dep.js"), "// dependency\n").expect("dependency");
        fs::write(root.join(".git/config"), "git config\n").expect("git config");

        let result = list_files_in_root(&root).expect("index");
        assert_eq!(
            result.files,
            paths(&root, &["README.md", "src/main.rs", "src/nested/mod.rs"])
        );
        assert!(!result.truncated);
        assert_eq!(result.scanned, 8);
        assert!(result
            .files
            .iter()
            .all(|path| Path::new(path).is_absolute()));

        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn caps_scanned_work_and_returned_files() {
        let root = temp_dir("limits");
        for index in 0..8 {
            fs::write(root.join(format!("file-{index}.txt")), "test\n").expect("file");
        }

        let result = collect_files(&root, 3, 8);
        assert_eq!(result.scanned, 3);
        assert_eq!(result.files.len(), 3);
        assert!(result.truncated);

        let result = collect_files(&root, 20, 2);
        assert_eq!(result.files.len(), 2);
        assert!(result.truncated);

        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn rejects_a_file_as_the_workspace_root() {
        let root = temp_dir("not-dir");
        let file = root.join("file.txt");
        fs::write(&file, "test\n").expect("file");

        let error = list_files_in_root(&file).expect_err("file root must fail");
        assert_eq!(error.code(), "not_a_folder");

        fs::remove_dir_all(root).ok();
    }

    #[cfg(unix)]
    #[test]
    fn does_not_follow_directory_or_file_symlinks() {
        use std::os::unix::fs::symlink;

        let root = temp_dir("links");
        let outside = temp_dir("outside");
        fs::create_dir(outside.join("nested")).expect("outside dir");
        fs::write(outside.join("nested/secret.txt"), "outside\n").expect("outside file");
        fs::write(root.join("visible.txt"), "inside\n").expect("inside file");
        symlink(&outside, root.join("linked-dir")).expect("directory link");
        symlink(
            outside.join("nested/secret.txt"),
            root.join("linked-file.txt"),
        )
        .expect("file link");

        let result = list_files_in_root(&root).expect("index");
        assert_eq!(result.files, paths(&root, &["visible.txt"]));

        fs::remove_dir_all(root).ok();
        fs::remove_dir_all(outside).ok();
    }
}
