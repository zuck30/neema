use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::paths::{path_to_string, resolve_existing_in_root, resolve_new_in_root};

/// Files above this size are not opened in the plain text editor.
pub const MAX_EDITABLE_BYTES: u64 = 2 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilePayload {
    pub path: String,
    pub content: String,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedFile {
    pub path: String,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatedEntry {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenamedEntry {
    pub old_path: String,
    pub path: String,
    pub name: String,
    pub is_dir: bool,
}

/// Read a UTF-8 text file from inside the opened root.
pub fn read_file_in_root(root: &Path, target: &Path) -> Result<FilePayload, AppError> {
    let path = resolve_existing_in_root(root, target)?;
    if !path.is_file() {
        return Err(AppError::NotFound);
    }
    let metadata =
        fs::metadata(&path).map_err(|error| AppError::from_io(error, "file metadata"))?;
    if metadata.len() > MAX_EDITABLE_BYTES {
        return Err(AppError::FileTooLarge);
    }
    let bytes = fs::read(&path).map_err(|error| AppError::from_io(error, "read file"))?;
    if bytes.contains(&0) {
        return Err(AppError::NotText);
    }
    let content = String::from_utf8(bytes).map_err(|_| AppError::NotText)?;
    Ok(FilePayload {
        path: path_to_string(&path)?,
        size: metadata.len(),
        content,
    })
}

/// Save UTF-8 text to a file inside the opened root, creating it when missing.
pub fn write_file_in_root(
    root: &Path,
    target: &Path,
    content: &str,
) -> Result<SavedFile, AppError> {
    let path = match resolve_existing_in_root(root, target) {
        Ok(existing) => existing,
        Err(AppError::NotFound) => resolve_new_in_root(root, target)?,
        Err(error) => return Err(error),
    };
    if path.is_dir() {
        return Err(AppError::NotAFolder);
    }
    fs::write(&path, content.as_bytes()).map_err(|error| AppError::from_io(error, "write file"))?;
    Ok(SavedFile {
        path: path_to_string(&path)?,
        size: content.len() as u64,
    })
}

/// A single path segment name that is safe to join under a parent directory.
fn validate_name(name: &str) -> Result<&str, AppError> {
    let name = name.trim();
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.contains('/')
        || name.contains('\\')
        || name.contains('\0')
    {
        return Err(AppError::InvalidName);
    }
    Ok(name)
}

/// Create an empty file or folder inside the opened root.
pub fn create_entry_in_root(
    root: &Path,
    parent: &Path,
    name: &str,
    is_dir: bool,
) -> Result<CreatedEntry, AppError> {
    let name = validate_name(name)?;
    let parent = if parent.as_os_str().is_empty() {
        root.to_path_buf()
    } else {
        resolve_existing_in_root(root, parent)?
    };
    if !parent.is_dir() {
        return Err(AppError::NotAFolder);
    }
    let target = parent.join(name);
    if target.exists() {
        return Err(AppError::AlreadyExists);
    }
    if is_dir {
        fs::create_dir(&target).map_err(|error| match error.kind() {
            std::io::ErrorKind::AlreadyExists => AppError::AlreadyExists,
            _ => AppError::from_io(error, "create folder"),
        })?;
    } else {
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&target)
            .map_err(|error| match error.kind() {
                std::io::ErrorKind::AlreadyExists => AppError::AlreadyExists,
                _ => AppError::from_io(error, "create file"),
            })?;
    }
    Ok(CreatedEntry {
        path: path_to_string(&target)?,
        name: name.to_owned(),
        is_dir,
    })
}

/// Rename a file or folder inside the opened root, keeping it in place.
pub fn rename_entry_in_root(
    root: &Path,
    target: &Path,
    new_name: &str,
) -> Result<RenamedEntry, AppError> {
    let name = validate_name(new_name)?;
    // Resolve only the parent so a symlink is renamed itself instead of its
    // target, while the parent check still keeps the path inside the root.
    let path = resolve_new_in_root(root, target)?;
    path.symlink_metadata()
        .map_err(|error| AppError::from_io(error, "rename source"))?;
    let parent = path.parent().ok_or(AppError::InvalidPath)?;
    let is_dir = path.is_dir();
    let old_path = path_to_string(&path)?;
    let destination = parent.join(name);
    if destination != path {
        if destination.symlink_metadata().is_ok() {
            // A case-only rename on a case-insensitive filesystem resolves to
            // the same file, so it must be allowed through.
            let same_file = destination
                .canonicalize()
                .ok()
                .zip(path.canonicalize().ok())
                .is_some_and(|(destination, source)| destination == source);
            if !same_file {
                return Err(AppError::AlreadyExists);
            }
        }
        fs::rename(&path, &destination)
            .map_err(|error| AppError::from_io(error, "rename entry"))?;
    }
    Ok(RenamedEntry {
        old_path,
        path: path_to_string(&destination)?,
        name: name.to_owned(),
        is_dir,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_ID: AtomicU64 = AtomicU64::new(1);

    fn temp_dir(label: &str) -> std::path::PathBuf {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("neema-files-{label}-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir.canonicalize().unwrap_or(dir)
    }

    #[test]
    fn reads_and_writes_text_inside_root() {
        let root = temp_dir("rw");
        let file = root.join("notes.txt");
        let saved = write_file_in_root(&root, &file, "hello\nworld").expect("write");
        assert_eq!(saved.size, 11);
        let payload = read_file_in_root(&root, &file).expect("read");
        assert_eq!(payload.content, "hello\nworld");
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn creates_files_and_folders_with_validation() {
        let root = temp_dir("create");
        let file = create_entry_in_root(&root, &root, "notes.txt", false).expect("create file");
        assert_eq!(file.name, "notes.txt");
        assert!(root.join("notes.txt").is_file());
        assert_eq!(
            create_entry_in_root(&root, &root, "notes.txt", false)
                .expect_err("duplicate rejected")
                .code(),
            "already_exists"
        );
        let folder = create_entry_in_root(&root, &root, "src", true).expect("create folder");
        assert!(root.join("src").is_dir());
        assert_eq!(
            create_entry_in_root(&root, &root, "../escape", false)
                .expect_err("bad name rejected")
                .code(),
            "invalid_name"
        );
        assert_eq!(
            create_entry_in_root(&root, &root, "  ", false)
                .expect_err("empty name rejected")
                .code(),
            "invalid_name"
        );
        let nested = create_entry_in_root(&root, Path::new(&folder.path), "main.rs", false)
            .expect("nested file");
        assert!(root.join("src/main.rs").is_file());
        assert_eq!(nested.name, "main.rs");
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn rejects_binary_and_oversized_files() {
        let root = temp_dir("guards");
        let binary = root.join("image.bin");
        File::create(&binary)
            .and_then(|mut file| file.write_all(&[0, 159, 146, 150]))
            .expect("write binary");
        assert_eq!(
            read_file_in_root(&root, &binary)
                .expect_err("binary rejected")
                .code(),
            "not_text"
        );

        let huge = root.join("huge.txt");
        let bytes = vec![b'a'; (MAX_EDITABLE_BYTES + 1) as usize];
        fs::write(&huge, bytes).expect("write huge");
        assert_eq!(
            read_file_in_root(&root, &huge)
                .expect_err("huge rejected")
                .code(),
            "file_too_large"
        );
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn renames_entries_and_rejects_conflicts() {
        let root = temp_dir("rename");
        fs::write(root.join("old.txt"), "hi").expect("write file");
        fs::create_dir(root.join("sub")).expect("create folder");

        let renamed =
            rename_entry_in_root(&root, &root.join("old.txt"), "new.txt").expect("rename file");
        assert_eq!(renamed.name, "new.txt");
        assert!(!renamed.is_dir);
        assert!(root.join("new.txt").is_file());
        assert!(!root.join("old.txt").exists());

        fs::write(root.join("other.txt"), "x").expect("write other");
        assert_eq!(
            rename_entry_in_root(&root, &root.join("new.txt"), "other.txt")
                .expect_err("conflict rejected")
                .code(),
            "already_exists"
        );
        assert_eq!(
            rename_entry_in_root(&root, &root.join("new.txt"), "../escape")
                .expect_err("bad name rejected")
                .code(),
            "invalid_name"
        );

        let renamed_dir =
            rename_entry_in_root(&root, &root.join("sub"), "nested").expect("rename folder");
        assert!(renamed_dir.is_dir);
        assert!(root.join("nested").is_dir());

        #[cfg(unix)]
        {
            // Renaming a symlink renames the link, not its target.
            std::os::unix::fs::symlink(root.join("new.txt"), root.join("link.txt"))
                .expect("symlink");
            let renamed_link = rename_entry_in_root(&root, &root.join("link.txt"), "alias.txt")
                .expect("rename link");
            assert_eq!(renamed_link.name, "alias.txt");
            assert!(root.join("new.txt").is_file());
            assert!(root.join("alias.txt").symlink_metadata().is_ok());
            assert!(!root.join("link.txt").symlink_metadata().is_ok());
        }
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn rejects_escape_attempts_through_parent_paths_and_symlinks() {
        let root = temp_dir("escape-root");
        let outside = temp_dir("escape-outside");
        let secret = outside.join("secret.txt");
        fs::write(&secret, "nope").expect("write secret");

        let outside_name = outside.file_name().expect("outside temp dir has a name");
        let traversal = root.join("..").join(outside_name).join("secret.txt");
        assert_eq!(
            read_file_in_root(&root, &traversal)
                .expect_err("traversal rejected")
                .code(),
            "outside_folder"
        );

        #[cfg(unix)]
        {
            let link = root.join("link.txt");
            std::os::unix::fs::symlink(&secret, &link).expect("symlink");
            assert_eq!(
                read_file_in_root(&root, &link)
                    .expect_err("symlink rejected")
                    .code(),
                "outside_folder"
            );
        }

        fs::remove_dir_all(root).ok();
        fs::remove_dir_all(outside).ok();
    }
}
