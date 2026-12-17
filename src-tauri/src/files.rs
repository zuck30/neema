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
