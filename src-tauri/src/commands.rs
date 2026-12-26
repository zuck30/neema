use std::path::{Path, PathBuf};
use std::sync::Arc;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_dialog::DialogExt;

use crate::agent::detect_agent;
use crate::error::AppError;
use crate::file_index::{list_files_in_root, WorkspaceFileList};
use crate::files::{
    create_entry_in_root, read_file_in_root, rename_entry_in_root, write_file_in_root,
    CreatedEntry, FilePayload, RenamedEntry, SavedFile,
};
use crate::git::{git_info, GitFileStatus, GitInfo};
use crate::paths::{path_to_string, resolve_existing_in_root};
use crate::pty::{shell_name, ExitCallback, OutputCallback, PtySession, SessionId};
use crate::search::{replace_in_root, search_in_root, ReplaceResult, SearchResult};
use crate::state::{AppState, RecentFolders};
use crate::tree::{list_dir_in_root, DirListing};
use crate::wallpaper::{
    cleanup_unreferenced_in, commit_wallpaper_in, copy_into_wallpapers, load_wallpaper_in,
    wallpaper_dir, WallpaperInfo, WALLPAPER_EXTENSIONS,
};
use crate::watch::start_watching;

#[derive(Clone, Debug, Serialize)]
pub struct OpenedFolder {
    pub root: String,
    pub name: String,
    pub git_branch: Option<String>,
    pub git_dirty: bool,
    pub git_files: std::collections::BTreeMap<String, GitFileStatus>,
    pub shell: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Bootstrap {
    pub last_folder: Option<String>,
    pub recent_folders: Vec<String>,
    pub shell: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct FsChangedPayload {
    pub dirs: Vec<String>,
    pub files: Vec<String>,
    pub git_changed: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct PtyOutputPayload {
    pub session_id: u64,
    pub pane_key: u32,
    pub data: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct PtyExitPayload {
    pub session_id: u64,
    pub pane_key: u32,
    pub code: Option<i32>,
}

async fn run_blocking<T, F>(work: F) -> Result<T, AppError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, AppError> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|error| {
            tracing::error!(%error, "blocking task failed");
            AppError::Internal
        })?
}

#[tauri::command(rename_all = "snake_case")]
pub async fn pick_folder(app: AppHandle) -> Result<Option<String>, AppError> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog().file().pick_folder(move |folder| {
        let _ = tx.send(folder);
    });
    let picked = rx.await.map_err(|error| {
        tracing::warn!(%error, "folder picker channel closed");
        AppError::DialogFailed
    })?;
    match picked {
        None => Ok(None),
        Some(file_path) => {
            let path = file_path.into_path().map_err(|error| {
                tracing::warn!(%error, "folder picker returned an unsupported path");
                AppError::InvalidPath
            })?;
            Ok(Some(path_to_string(&path)?))
        }
    }
}

#[tauri::command(rename_all = "snake_case")]
pub async fn open_folder(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<OpenedFolder, AppError> {
    let _guard = state.session_ops.lock().await;
    let requested = PathBuf::from(&path);
    let (
        canonical,
        GitInfo {
            branch,
            dirty,
            files,
        },
    ) = run_blocking(move || {
        let canonical = requested
            .canonicalize()
            .map_err(|error| match error.kind() {
                std::io::ErrorKind::NotFound => AppError::FolderNotFound,
                std::io::ErrorKind::PermissionDenied => AppError::PermissionDenied,
                _ => AppError::from_io(error, "canonicalize folder"),
            })?;
        if !canonical.is_dir() {
            return Err(AppError::NotAFolder);
        }
        let git = git_info(&canonical);
        Ok((canonical, git))
    })
    .await?;

    let root_string = path_to_string(&canonical)?;
    let name = canonical
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned)
        .unwrap_or_else(|| root_string.clone());

    // Start the new watcher before touching the old state, so a watcher
    // failure leaves the previously opened folder untouched.
    let app_for_events = app.clone();
    let watch_root = canonical.clone();
    let watcher = run_blocking(move || {
        start_watching(&watch_root, move |dirs, files, git_changed| {
            if let Err(error) = app_for_events.emit(
                "fs_changed",
                FsChangedPayload {
                    dirs,
                    files,
                    git_changed,
                },
            ) {
                tracing::warn!(%error, "could not emit fs_changed");
            }
        })
    })
    .await?;

    let previous_sessions = state.take_sessions();
    let previous_watcher = state.replace_watcher(Some(watcher));
    run_blocking(move || {
        for session in previous_sessions {
            session.shutdown();
        }
        drop(previous_watcher);
        Ok(())
    })
    .await?;

    state.set_root(Some(canonical))?;
    state.record_folder(&root_string);
    tracing::info!(root = %root_string, "opened folder");

    Ok(OpenedFolder {
        root: root_string,
        name,
        git_branch: branch,
        git_dirty: dirty,
        git_files: files,
        shell: shell_name(),
    })
}

#[tauri::command(rename_all = "snake_case")]
pub async fn git_status(state: State<'_, AppState>) -> Result<GitInfo, AppError> {
    let root = state.root()?;
    run_blocking(move || Ok(git_info(&root))).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn list_dir(
    state: State<'_, AppState>,
    path: String,
    show_hidden: bool,
    offset: usize,
    limit: usize,
) -> Result<DirListing, AppError> {
    let root = state.root()?;
    run_blocking(move || list_dir_in_root(&root, Path::new(&path), show_hidden, offset, limit))
        .await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn list_workspace_files(
    state: State<'_, AppState>,
) -> Result<WorkspaceFileList, AppError> {
    let root = state.root()?;
    run_blocking(move || list_files_in_root(&root)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn search_files(
    state: State<'_, AppState>,
    query: String,
    match_case: bool,
) -> Result<SearchResult, AppError> {
    let root = state.root()?;
    run_blocking(move || search_in_root(&root, &query, match_case)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn replace_files(
    state: State<'_, AppState>,
    query: String,
    replacement: String,
    match_case: bool,
) -> Result<ReplaceResult, AppError> {
    let root = state.root()?;
    run_blocking(move || replace_in_root(&root, &query, &replacement, match_case)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn read_file(state: State<'_, AppState>, path: String) -> Result<FilePayload, AppError> {
    let root = state.root()?;
    run_blocking(move || read_file_in_root(&root, Path::new(&path))).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn write_file(
    state: State<'_, AppState>,
    path: String,
    content: String,
) -> Result<SavedFile, AppError> {
    let root = state.root()?;
    run_blocking(move || write_file_in_root(&root, Path::new(&path), &content)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn create_entry(
    state: State<'_, AppState>,
    parent_path: String,
    name: String,
    is_dir: bool,
) -> Result<CreatedEntry, AppError> {
    let root = state.root()?;
    run_blocking(move || create_entry_in_root(&root, Path::new(&parent_path), &name, is_dir)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn rename_entry(
    state: State<'_, AppState>,
    path: String,
    new_name: String,
) -> Result<RenamedEntry, AppError> {
    let root = state.root()?;
    run_blocking(move || rename_entry_in_root(&root, Path::new(&path), &new_name)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn terminal_agent(
    state: State<'_, AppState>,
    session_id: u64,
) -> Result<Option<String>, AppError> {
    let Some(session) = state.session(SessionId(session_id)) else {
        return Ok(None);
    };
    let Some(shell_pid) = session.pid() else {
        return Ok(None);
    };
    let foreground_pid = session.foreground_pid();
    run_blocking(move || Ok(detect_agent(shell_pid, foreground_pid))).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn pick_wallpaper(app: AppHandle) -> Result<Option<WallpaperInfo>, AppError> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .add_filter("Images", WALLPAPER_EXTENSIONS)
        .pick_file(move |file| {
            let _ = tx.send(file);
        });
    let picked = rx.await.map_err(|error| {
        tracing::warn!(%error, "wallpaper picker channel closed");
        AppError::DialogFailed
    })?;
    let Some(file_path) = picked else {
        return Ok(None);
    };
    let source = file_path.into_path().map_err(|error| {
        tracing::warn!(%error, "wallpaper picker returned an unsupported path");
        AppError::InvalidPath
    })?;
    run_blocking(move || {
        let dir = wallpaper_dir(&app)?;
        copy_into_wallpapers(&dir, &source).map(Some)
    })
    .await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn get_wallpaper(app: AppHandle) -> Result<Option<WallpaperInfo>, AppError> {
    run_blocking(move || {
        let dir = wallpaper_dir(&app)?;
        let _ = cleanup_unreferenced_in(&dir);
        Ok(load_wallpaper_in(&dir))
    })
    .await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn commit_wallpaper(
    app: AppHandle,
    path: Option<String>,
    name: Option<String>,
) -> Result<Option<WallpaperInfo>, AppError> {
    run_blocking(move || {
        let dir = wallpaper_dir(&app)?;
        let selected = path.as_deref().map(Path::new);
        commit_wallpaper_in(&dir, selected, name.as_deref())
    })
    .await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn discard_wallpaper(app: AppHandle) -> Result<(), AppError> {
    run_blocking(move || {
        let dir = wallpaper_dir(&app)?;
        if dir.exists() {
            cleanup_unreferenced_in(&dir)?;
        }
        Ok(())
    })
    .await
}

#[tauri::command(rename_all = "snake_case")]
pub fn get_bootstrap(state: State<'_, AppState>) -> Result<Bootstrap, AppError> {
    let RecentFolders {
        last_folder,
        recent_folders,
    } = state.snapshot_recent();
    Ok(Bootstrap {
        last_folder,
        recent_folders,
        shell: shell_name(),
    })
}

#[tauri::command(rename_all = "snake_case")]
pub async fn spawn_shell(
    app: AppHandle,
    state: State<'_, AppState>,
    cwd: String,
    cols: u16,
    rows: u16,
    pane_key: u32,
) -> Result<u64, AppError> {
    let _guard = state.session_ops.lock().await;
    let root = state.root()?;
    let canonical_cwd = if cwd.is_empty() {
        root.clone()
    } else {
        resolve_existing_in_root(&root, Path::new(&cwd))?
    };
    if !canonical_cwd.is_dir() {
        return Err(AppError::NotAFolder);
    }

    let session_id = state.next_session_id();
    let app_for_output = app.clone();
    let on_output: OutputCallback = Arc::new(move |id: SessionId, data: String| {
        let payload = PtyOutputPayload {
            session_id: id.get(),
            pane_key,
            data,
        };
        if let Err(error) = app_for_output.emit("pty_output", payload) {
            tracing::warn!(%error, "could not emit pty_output");
        }
    });
    let app_for_exit = app.clone();
    let on_exit: ExitCallback = Arc::new(move |id: SessionId, code: Option<i32>| {
        let payload = PtyExitPayload {
            session_id: id.get(),
            pane_key,
            code,
        };
        if let Err(error) = app_for_exit.emit("pty_exit", payload) {
            tracing::warn!(%error, "could not emit pty_exit");
        }
    });

    let session = run_blocking(move || {
        PtySession::spawn(session_id, &canonical_cwd, cols, rows, on_output, on_exit)
    })
    .await?;
    state.store_session(session)?;
    tracing::info!(session_id = session_id.get(), pane_key, "shell spawned");
    Ok(session_id.get())
}

#[tauri::command(rename_all = "snake_case")]
pub async fn write_pty(
    state: State<'_, AppState>,
    session_id: u64,
    data: String,
) -> Result<(), AppError> {
    let bytes = STANDARD.decode(data.as_bytes()).map_err(|error| {
        tracing::warn!(%error, "pty input was not valid base64");
        AppError::Internal
    })?;
    let session = state
        .session(SessionId(session_id))
        .ok_or(AppError::NoSession)?;
    run_blocking(move || session.write_bytes(&bytes)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn resize_pty(
    state: State<'_, AppState>,
    session_id: u64,
    cols: u16,
    rows: u16,
) -> Result<(), AppError> {
    let session = state
        .session(SessionId(session_id))
        .ok_or(AppError::NoSession)?;
    run_blocking(move || session.resize(cols, rows)).await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn kill_pty(state: State<'_, AppState>, session_id: u64) -> Result<(), AppError> {
    let _guard = state.session_ops.lock().await;
    if let Some(session) = state.take_session_with_id(SessionId(session_id)) {
        run_blocking(move || {
            session.shutdown();
            Ok(())
        })
        .await?;
    }
    Ok(())
}
