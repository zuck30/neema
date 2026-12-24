use std::io;

use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

/// Domain error for every backend command.
///
/// The variant carries the plain-language message shown in the UI while the
/// `code` field stays stable so the frontend can distinguish recoverable cases.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("open a folder first")]
    NoFolder,
    #[error("that folder does not exist")]
    FolderNotFound,
    #[error("that path is not a folder")]
    NotAFolder,
    #[error("that path is outside the opened folder")]
    OutsideFolder,
    #[error("permission denied")]
    PermissionDenied,
    #[error("that path is not available")]
    NotFound,
    #[error("path is not valid unicode")]
    InvalidPath,
    #[error("file is too large to edit")]
    FileTooLarge,
    #[error("file is not valid text")]
    NotText,
    #[error("a file or folder with that name already exists")]
    AlreadyExists,
    #[error("enter a valid name")]
    InvalidName,
    #[error("terminal session is not running")]
    NoSession,
    #[error("terminal session is already running")]
    SessionExists,
    #[error("could not start the terminal")]
    ShellFailed,
    #[error("could not read the filesystem")]
    FsFailed,
    #[error("could not watch the folder for changes")]
    WatchFailed,
    #[error("could not save the recent folders")]
    ConfigFailed,
    #[error("could not open the folder picker")]
    DialogFailed,
    #[error("that file is not a supported image")]
    UnsupportedImage,
    #[error("that image is too large for a wallpaper")]
    ImageTooLarge,
    #[error("something went wrong")]
    Internal,
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::NoFolder => "no_folder",
            Self::FolderNotFound | Self::NotFound => "not_found",
            Self::NotAFolder => "not_a_folder",
            Self::OutsideFolder => "outside_folder",
            Self::PermissionDenied => "permission_denied",
            Self::InvalidPath => "invalid_path",
            Self::FileTooLarge => "file_too_large",
            Self::NotText => "not_text",
            Self::AlreadyExists => "already_exists",
            Self::InvalidName => "invalid_name",
            Self::NoSession => "no_session",
            Self::SessionExists => "session_exists",
            Self::ShellFailed => "shell_failed",
            Self::FsFailed => "fs_failed",
            Self::WatchFailed => "watch_failed",
            Self::ConfigFailed => "config_failed",
            Self::DialogFailed => "dialog_failed",
            Self::UnsupportedImage => "unsupported_image",
            Self::ImageTooLarge => "image_too_large",
            Self::Internal => "internal",
        }
    }

    /// Map an IO error without leaking platform detail into the UI.
    pub fn from_io(error: io::Error, context: &'static str) -> Self {
        tracing::warn!(%error, context, "filesystem operation failed");
        match error.kind() {
            io::ErrorKind::NotFound => Self::NotFound,
            io::ErrorKind::PermissionDenied => Self::PermissionDenied,
            _ => Self::FsFailed,
        }
    }
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("AppError", 2)?;
        state.serialize_field("code", self.code())?;
        state.serialize_field("message", &self.to_string())?;
        state.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn io_errors_map_to_plain_language_codes() {
        let missing = io::Error::new(io::ErrorKind::NotFound, "gone");
        assert_eq!(AppError::from_io(missing, "test").code(), "not_found");

        let denied = io::Error::new(io::ErrorKind::PermissionDenied, "nope");
        assert_eq!(
            AppError::from_io(denied, "test").code(),
            "permission_denied"
        );
    }

    #[test]
    fn serializes_code_and_message() {
        let value = serde_json::to_value(AppError::OutsideFolder).expect("serialize");
        assert_eq!(value["code"], "outside_folder");
        assert_eq!(value["message"], "that path is outside the opened folder");
    }
}
