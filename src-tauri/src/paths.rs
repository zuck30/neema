use std::path::{Component, Path, PathBuf};

use crate::error::AppError;

/// Canonicalize the opened root folder so every later check compares like with like.
pub fn canonical_root(root: &Path) -> Result<PathBuf, AppError> {
    let canonical = root
        .canonicalize()
        .map_err(|error| AppError::from_io(error, "canonicalize root"))?;
    if !canonical.is_dir() {
        return Err(AppError::NotAFolder);
    }
    Ok(canonical)
}

/// Canonicalize a path and require it to live inside the opened root.
///
/// Symlinks are resolved before the prefix check, so a link pointing outside the
/// root is rejected even though its textual path looks safe.
pub fn resolve_existing_in_root(root: &Path, target: &Path) -> Result<PathBuf, AppError> {
    let canonical = target
        .canonicalize()
        .map_err(|error| AppError::from_io(error, "canonicalize target"))?;
    if !canonical.starts_with(root) {
        return Err(AppError::OutsideFolder);
    }
    Ok(canonical)
}

/// Resolve a path that may not exist yet, requiring its parent to be inside root.
pub fn resolve_new_in_root(root: &Path, target: &Path) -> Result<PathBuf, AppError> {
    let parent = target.parent().ok_or(AppError::InvalidPath)?;
    let name = target.file_name().ok_or(AppError::InvalidPath)?;
    let mut components = Path::new(name).components();
    match (components.next(), components.next()) {
        (Some(Component::Normal(_)), None) => {}
        _ => return Err(AppError::InvalidPath),
    }
    let canonical_parent = parent
        .canonicalize()
        .map_err(|error| AppError::from_io(error, "canonicalize parent"))?;
    if !canonical_parent.starts_with(root) {
        return Err(AppError::OutsideFolder);
    }
    Ok(canonical_parent.join(name))
}

/// Frontend payloads are JSON strings; refuse to silently mangle odd paths.
pub fn path_to_string(path: &Path) -> Result<String, AppError> {
    path.to_str()
        .map(str::to_owned)
        .ok_or(AppError::InvalidPath)
}
