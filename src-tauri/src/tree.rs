use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::paths::{path_to_string, resolve_existing_in_root};

/// Noisy folders that are never useful while browsing a repo in neema.
pub const IGNORED_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "_site",
    ".jekyll-cache",
    ".next",
    "dist",
    "build",
    "vendor",
];

/// Maximum number of children returned for one directory listing.
pub const PAGE_SIZE: usize = 500;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreeEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub is_symlink: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirListing {
    pub path: String,
    pub entries: Vec<TreeEntry>,
    pub total: usize,
    pub has_more: bool,
}

/// Check whether a directory name belongs to the skip list.
pub fn is_ignored_dir(name: &str, is_dir: bool) -> bool {
    is_dir && IGNORED_DIRS.contains(&name)
}

/// Sort folders before files, then alphabetically and case-insensitively.
pub fn sort_entries(entries: &mut [TreeEntry]) {
    entries.sort_by(|left, right| {
        right
            .is_dir
            .cmp(&left.is_dir)
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
            .then_with(|| left.name.cmp(&right.name))
    });
}

#[derive(Clone, Debug)]
struct RawEntry {
    name: String,
    is_dir: bool,
    is_symlink: bool,
}

/// Pure filtering + pagination step so the rules can be unit tested directly.
fn page_listing(
    dir: &Path,
    raw: Vec<RawEntry>,
    show_hidden: bool,
    offset: usize,
    limit: usize,
) -> Result<DirListing, AppError> {
    let mut entries: Vec<TreeEntry> = raw
        .into_iter()
        .filter(|entry| show_hidden || !entry.name.starts_with('.'))
        .filter(|entry| !is_ignored_dir(&entry.name, entry.is_dir))
        .map(|entry| TreeEntry {
            path: dir.join(&entry.name).to_string_lossy().into_owned(),
            name: entry.name,
            is_dir: entry.is_dir,
            is_symlink: entry.is_symlink,
        })
        .collect();
    sort_entries(&mut entries);
    let total = entries.len();
    let limit = limit.clamp(1, PAGE_SIZE);
    let page: Vec<TreeEntry> = entries.into_iter().skip(offset).take(limit).collect();
    let has_more = offset.saturating_add(page.len()) < total;
    Ok(DirListing {
        path: path_to_string(dir)?,
        entries: page,
        total,
        has_more,
    })
}

/// List one directory lazily. Only the requested page is returned.
pub fn list_dir_in_root(
    root: &Path,
    target: &Path,
    show_hidden: bool,
    offset: usize,
    limit: usize,
) -> Result<DirListing, AppError> {
    let dir = resolve_existing_in_root(root, target)?;
    if !dir.is_dir() {
        return Err(AppError::NotAFolder);
    }
    let read_dir = fs::read_dir(&dir).map_err(|error| AppError::from_io(error, "read_dir"))?;
    let mut raw = Vec::new();
    for entry in read_dir {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                tracing::debug!(%error, "skipping unreadable directory entry");
                continue;
            }
        };
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            tracing::debug!("skipping non-unicode directory entry");
            continue;
        };
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(error) => {
                tracing::debug!(%error, name, "skipping entry without file type");
                continue;
            }
        };
        raw.push(RawEntry {
            name,
            // Symlinks are never expanded as folders, which keeps the tree loop-free.
            is_dir: file_type.is_dir(),
            is_symlink: file_type.is_symlink(),
        });
    }
    page_listing(&dir, raw, show_hidden, offset, limit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_ID: AtomicU64 = AtomicU64::new(1);

    fn temp_dir(label: &str) -> std::path::PathBuf {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("neema-tree-{label}-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir.canonicalize().unwrap_or(dir)
    }

    #[test]
    fn sorts_folders_before_files_alphabetically() {
        let dir = temp_dir("sort");
        fs::create_dir(dir.join("zeta")).expect("dir");
        fs::create_dir(dir.join("Alpha")).expect("dir");
        File::create(dir.join("beta.txt")).expect("file");
        File::create(dir.join("alpha.md")).expect("file");

        let listing =
            list_dir_in_root(&dir, &dir, true, 0, PAGE_SIZE).expect("listing should succeed");
        let names: Vec<&str> = listing.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["Alpha", "zeta", "alpha.md", "beta.txt"]);
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn hides_dotfiles_and_noisy_folders() {
        let dir = temp_dir("filter");
        fs::create_dir(dir.join(".git")).expect("dir");
        fs::create_dir(dir.join("node_modules")).expect("dir");
        fs::create_dir(dir.join("src")).expect("dir");
        File::create(dir.join(".env")).expect("file");
        File::create(dir.join("main.rs")).expect("file");

        let hidden_off =
            list_dir_in_root(&dir, &dir, false, 0, PAGE_SIZE).expect("listing should succeed");
        let names: Vec<&str> = hidden_off.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["src", "main.rs"]);

        let hidden_on =
            list_dir_in_root(&dir, &dir, true, 0, PAGE_SIZE).expect("listing should succeed");
        let names: Vec<&str> = hidden_on.entries.iter().map(|e| e.name.as_str()).collect();
        // .git stays hidden because it is on the noisy-folder skip list.
        assert_eq!(names, vec!["src", ".env", "main.rs"]);
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn pages_large_directories_at_most_500_at_a_time() {
        let dir = temp_dir("page");
        let raw: Vec<RawEntry> = (0..1200)
            .map(|index| RawEntry {
                name: format!("file-{index:04}.txt"),
                is_dir: false,
                is_symlink: false,
            })
            .collect();

        let first = page_listing(&dir, raw.clone(), false, 0, 500).expect("first page");
        assert_eq!(first.entries.len(), 500);
        assert_eq!(first.total, 1200);
        assert!(first.has_more);

        let last = page_listing(&dir, raw, false, 1000, 500).expect("last page");
        assert_eq!(last.entries.len(), 200);
        assert!(!last.has_more);
        assert_eq!(last.entries[0].name, "file-1000.txt");
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn rejects_paths_outside_the_opened_root() {
        let root = temp_dir("root");
        let outside = temp_dir("outside");
        let error = list_dir_in_root(&root, &outside, false, 0, PAGE_SIZE)
            .expect_err("outside folder must be rejected");
        assert_eq!(error.code(), "outside_folder");
        fs::remove_dir_all(root).ok();
        fs::remove_dir_all(outside).ok();
    }
}
