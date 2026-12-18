use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

/// Per-file working tree status reported by git porcelain output.
///
/// `index` is the staged status letter, `worktree` is the unstaged status
/// letter. Both are `None` when that side of the change has no status.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitFileStatus {
    pub index: Option<String>,
    pub worktree: Option<String>,
    pub staged: bool,
    pub unstaged: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitInfo {
    pub branch: Option<String>,
    pub dirty: bool,
    pub files: BTreeMap<String, GitFileStatus>,
}

/// Best-effort read of the current branch and working tree state.
///
/// Missing git or a non-repository folder simply yields empty info.
pub fn git_info(root: &Path) -> GitInfo {
    let branch = git_output(root, &["rev-parse", "--abbrev-ref", "HEAD"])
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty());
    let files = git_file_statuses(root);
    let dirty = !files.is_empty();
    GitInfo {
        branch,
        dirty,
        files,
    }
}

fn git_file_statuses(root: &Path) -> BTreeMap<String, GitFileStatus> {
    let Some(output) = git_output_bytes(
        root,
        &["status", "--porcelain=v1", "-z", "--untracked-files=all"],
    ) else {
        return BTreeMap::new();
    };
    let Some(top) = repository_top(root) else {
        return BTreeMap::new();
    };
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    parse_porcelain_z(&output)
        .into_iter()
        .filter_map(|entry| {
            let absolute = normalize_path(&top.join(&entry.path));
            if !absolute.starts_with(&root) {
                return None;
            }
            let key = absolute.to_string_lossy().into_owned();
            Some((
                key,
                GitFileStatus {
                    index: entry.index,
                    worktree: entry.worktree,
                    staged: entry.staged,
                    unstaged: entry.unstaged,
                },
            ))
        })
        .collect()
}

fn repository_top(root: &Path) -> Option<PathBuf> {
    let text = git_output(root, &["rev-parse", "--show-toplevel"])?;
    let path = PathBuf::from(text.trim());
    if path.as_os_str().is_empty() {
        return None;
    }
    Some(path.canonicalize().unwrap_or(path))
}

fn normalize_path(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    normalized
}

#[derive(Debug, PartialEq, Eq)]
struct PorcelainEntry {
    path: String,
    index: Option<String>,
    worktree: Option<String>,
    staged: bool,
    unstaged: bool,
}

fn parse_porcelain_z(bytes: &[u8]) -> Vec<PorcelainEntry> {
    let mut entries = Vec::new();
    let mut tokens = bytes
        .split(|byte| *byte == 0)
        .filter(|token| !token.is_empty());
    while let Some(token) = tokens.next() {
        if token.len() < 4 || token[2] != b' ' {
            continue;
        }
        let index_byte = token[0];
        let worktree_byte = token[1];
        let path = String::from_utf8_lossy(&token[3..]).into_owned();
        // Renames and copies include the original path as a second NUL token.
        if matches!(index_byte, b'R' | b'C') || matches!(worktree_byte, b'R' | b'C') {
            let _original = tokens.next();
        }
        if index_byte == b'!' && worktree_byte == b'!' {
            continue;
        }
        let untracked = index_byte == b'?' && worktree_byte == b'?';
        let index = if untracked || index_byte == b' ' {
            None
        } else {
            Some((index_byte as char).to_string())
        };
        let worktree = if index_byte == b'?' && worktree_byte == b'?' {
            Some("?".to_owned())
        } else if worktree_byte == b' ' {
            None
        } else {
            Some((worktree_byte as char).to_string())
        };
        let staged = index.is_some();
        let unstaged = worktree.is_some();
        entries.push(PorcelainEntry {
            path,
            index,
            worktree,
            staged,
            unstaged,
        });
    }
    entries
}

fn git_output(root: &Path, args: &[&str]) -> Option<String> {
    String::from_utf8(git_output_bytes(root, args)?).ok()
}

fn git_output_bytes(root: &Path, args: &[&str]) -> Option<Vec<u8>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(output.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn parses_porcelain_entries_and_renames() {
        let raw =
            b" M src/main.rs\0?? notes.md\0A  src/lib.rs\0MM crates/ui/app.rs\0R  new.rs\0old.rs\0";
        let entries = parse_porcelain_z(raw);
        assert_eq!(entries.len(), 5);
        assert_eq!(entries[0].path, "src/main.rs");
        assert_eq!(entries[0].index, None);
        assert_eq!(entries[0].worktree.as_deref(), Some("M"));
        assert!(!entries[0].staged);
        assert!(entries[0].unstaged);

        assert_eq!(entries[1].path, "notes.md");
        assert_eq!(entries[1].index, None);
        assert_eq!(entries[1].worktree.as_deref(), Some("?"));
        assert!(entries[1].unstaged);

        assert_eq!(entries[2].path, "src/lib.rs");
        assert_eq!(entries[2].index.as_deref(), Some("A"));
        assert_eq!(entries[2].worktree, None);
        assert!(entries[2].staged);

        assert_eq!(entries[3].path, "crates/ui/app.rs");
        assert_eq!(entries[3].index.as_deref(), Some("M"));
        assert_eq!(entries[3].worktree.as_deref(), Some("M"));
        assert!(entries[3].staged && entries[3].unstaged);

        assert_eq!(entries[4].path, "new.rs");
        assert_eq!(entries[4].index.as_deref(), Some("R"));
        assert!(entries[4].staged);
    }

    #[test]
    fn reads_file_statuses_from_a_real_repository() {
        let id = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("neema-git-{}-{id}", std::process::id()));
        fs::create_dir_all(root.join("sub")).expect("create dir");
        let run = |args: &[&str]| {
            Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(args)
                .output()
                .expect("run git");
        };
        run(&["init", "-q"]);
        run(&["config", "user.email", "test@example.com"]);
        run(&["config", "user.name", "Test"]);
        fs::write(root.join("tracked.txt"), "one\n").expect("write");
        fs::write(root.join("staged.txt"), "one\n").expect("write");
        run(&["add", "."]);
        run(&["commit", "-qm", "initial"]);

        fs::write(root.join("tracked.txt"), "two\n").expect("modify");
        fs::write(root.join("staged.txt"), "two\n").expect("modify");
        run(&["add", "staged.txt"]);
        fs::write(root.join("untracked.txt"), "new\n").expect("write");

        let info = git_info(&root);
        assert!(info.branch.is_some());
        assert!(info.dirty);
        let tracked = root.canonicalize().expect("canonical").join("tracked.txt");
        let staged = root.canonicalize().expect("canonical").join("staged.txt");
        let untracked = root
            .canonicalize()
            .expect("canonical")
            .join("untracked.txt");
        let tracked_key = tracked.to_string_lossy().into_owned();
        let staged_key = staged.to_string_lossy().into_owned();
        let untracked_key = untracked.to_string_lossy().into_owned();
        assert_eq!(
            info.files
                .get(&tracked_key)
                .and_then(|s| s.worktree.clone()),
            Some("M".into())
        );
        assert!(info.files.get(&staged_key).is_some_and(|s| s.staged));
        assert_eq!(
            info.files
                .get(&untracked_key)
                .and_then(|s| s.worktree.clone()),
            Some("?".into())
        );
        fs::remove_dir_all(root).ok();
    }
}
