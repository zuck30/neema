use std::collections::BTreeMap;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::json;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

use crate::bridge;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

impl ApiError {
    fn local(message: impl Into<String>) -> Self {
        Self {
            code: "local".into(),
            message: message.into(),
        }
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.message)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenedFolder {
    pub root: String,
    pub name: String,
    pub git_branch: Option<String>,
    pub git_dirty: bool,
    #[serde(default)]
    pub git_files: BTreeMap<String, GitFileStatus>,
    pub shell: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bootstrap {
    pub last_folder: Option<String>,
    pub recent_folders: Vec<String>,
    pub shell: String,
}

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

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceFileList {
    pub files: Vec<String>,
    pub scanned: usize,
    pub truncated: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchMatch {
    pub line: u32,
    pub column: u32,
    pub start: usize,
    pub end: usize,
    pub preview: String,
    pub preview_start: usize,
    pub preview_end: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WallpaperInfo {
    pub path: String,
    pub name: String,
    pub version: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FsChangedPayload {
    pub dirs: Vec<String>,
    #[serde(default)]
    pub files: Vec<String>,
    #[serde(default)]
    pub git_changed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtyOutputPayload {
    pub session_id: u64,
    pub pane_key: u32,
    pub data: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtyExitPayload {
    pub session_id: u64,
    pub pane_key: u32,
    pub code: Option<i32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DragDropPayload {
    pub paths: Vec<String>,
}

#[derive(Deserialize)]
struct ErrorPayload {
    code: String,
    message: String,
}

fn parse_error(value: JsValue) -> ApiError {
    if let Ok(payload) = serde_wasm_bindgen::from_value::<ErrorPayload>(value.clone()) {
        return ApiError {
            code: payload.code,
            message: payload.message,
        };
    }
    if let Some(message) = value.as_string() {
        return ApiError {
            code: "error".into(),
            message,
        };
    }
    ApiError {
        code: "error".into(),
        message: "something went wrong".into(),
    }
}

async fn invoke_raw(command: &str, args: serde_json::Value) -> Result<JsValue, ApiError> {
    let args_js = serde_wasm_bindgen::to_value(&args)
        .map_err(|error| ApiError::local(format!("could not prepare request: {error}")))?;
    let promise = bridge::invoke(command, args_js);
    JsFuture::from(promise).await.map_err(parse_error)
}

async fn call<T: DeserializeOwned>(command: &str, args: serde_json::Value) -> Result<T, ApiError> {
    let value = invoke_raw(command, args).await?;
    serde_wasm_bindgen::from_value::<T>(value)
        .map_err(|error| ApiError::local(format!("unexpected response: {error}")))
}

pub async fn pick_folder() -> Result<Option<String>, ApiError> {
    call("pick_folder", json!({})).await
}

pub async fn open_folder(path: &str) -> Result<OpenedFolder, ApiError> {
    call("open_folder", json!({ "path": path })).await
}

pub async fn git_status() -> Result<GitInfo, ApiError> {
    call("git_status", json!({})).await
}

pub async fn list_dir(
    path: &str,
    show_hidden: bool,
    offset: usize,
    limit: usize,
) -> Result<DirListing, ApiError> {
    call(
        "list_dir",
        json!({
            "path": path,
            "show_hidden": show_hidden,
            "offset": offset,
            "limit": limit,
        }),
    )
    .await
}

pub async fn list_workspace_files() -> Result<WorkspaceFileList, ApiError> {
    call("list_workspace_files", json!({})).await
}

pub async fn read_file(path: &str) -> Result<FilePayload, ApiError> {
    call("read_file", json!({ "path": path })).await
}

pub async fn search_files(query: &str, match_case: bool) -> Result<SearchResult, ApiError> {
    call(
        "search_files",
        json!({ "query": query, "match_case": match_case }),
    )
    .await
}

pub async fn replace_files(
    query: &str,
    replacement: &str,
    match_case: bool,
) -> Result<ReplaceResult, ApiError> {
    call(
        "replace_files",
        json!({ "query": query, "replacement": replacement, "match_case": match_case }),
    )
    .await
}

pub async fn write_file(path: &str, content: &str) -> Result<SavedFile, ApiError> {
    call("write_file", json!({ "path": path, "content": content })).await
}

pub async fn create_entry(
    parent_path: &str,
    name: &str,
    is_dir: bool,
) -> Result<CreatedEntry, ApiError> {
    call(
        "create_entry",
        json!({ "parent_path": parent_path, "name": name, "is_dir": is_dir }),
    )
    .await
}

pub async fn rename_entry(path: &str, new_name: &str) -> Result<RenamedEntry, ApiError> {
    call(
        "rename_entry",
        json!({ "path": path, "new_name": new_name }),
    )
    .await
}

pub async fn terminal_agent(session_id: u64) -> Result<Option<String>, ApiError> {
    call("terminal_agent", json!({ "session_id": session_id })).await
}

pub async fn get_bootstrap() -> Result<Bootstrap, ApiError> {
    call("get_bootstrap", json!({})).await
}

pub async fn get_wallpaper() -> Result<Option<WallpaperInfo>, ApiError> {
    call("get_wallpaper", json!({})).await
}

pub async fn pick_wallpaper() -> Result<Option<WallpaperInfo>, ApiError> {
    call("pick_wallpaper", json!({})).await
}

pub async fn commit_wallpaper(
    path: Option<String>,
    name: Option<String>,
) -> Result<Option<WallpaperInfo>, ApiError> {
    call("commit_wallpaper", json!({ "path": path, "name": name })).await
}

pub async fn discard_wallpaper() -> Result<(), ApiError> {
    invoke_raw("discard_wallpaper", json!({})).await.map(|_| ())
}

pub async fn spawn_shell(cwd: &str, cols: u16, rows: u16, pane_key: u32) -> Result<u64, ApiError> {
    call(
        "spawn_shell",
        json!({ "cwd": cwd, "cols": cols, "rows": rows, "pane_key": pane_key }),
    )
    .await
}

pub async fn write_pty(session_id: u64, data: &str) -> Result<(), ApiError> {
    invoke_raw(
        "write_pty",
        json!({ "session_id": session_id, "data": data }),
    )
    .await
    .map(|_| ())
}

pub async fn resize_pty(session_id: u64, cols: u16, rows: u16) -> Result<(), ApiError> {
    invoke_raw(
        "resize_pty",
        json!({ "session_id": session_id, "cols": cols, "rows": rows }),
    )
    .await
    .map(|_| ())
}

pub async fn kill_pty(session_id: u64) -> Result<(), ApiError> {
    invoke_raw("kill_pty", json!({ "session_id": session_id }))
        .await
        .map(|_| ())
}

/// Subscribe to a backend event with a typed payload for the lifetime of the window.
pub async fn listen<T>(event: &str, mut handler: impl FnMut(T) + 'static) -> Result<(), ApiError>
where
    T: DeserializeOwned + 'static,
{
    let event_name = event.to_owned();
    let closure = Closure::<dyn FnMut(JsValue)>::new(move |payload: JsValue| {
        match serde_wasm_bindgen::from_value::<T>(payload) {
            Ok(parsed) => handler(parsed),
            Err(error) => {
                tracing::warn!(%error, event = %event_name, "could not parse event payload");
            }
        }
    });
    let promise = bridge::listen(event, closure.as_ref().unchecked_ref());
    let _unlisten = JsFuture::from(promise).await.map_err(parse_error)?;
    closure.forget();
    Ok(())
}

/// Subscribe to a backend event when only its arrival matters.
pub async fn listen_signal<F>(event: &str, mut handler: F) -> Result<(), ApiError>
where
    F: FnMut() + 'static,
{
    let closure = Closure::<dyn FnMut(JsValue)>::new(move |_payload: JsValue| {
        handler();
    });
    let promise = bridge::listen(event, closure.as_ref().unchecked_ref());
    let _unlisten = JsFuture::from(promise).await.map_err(parse_error)?;
    closure.forget();
    Ok(())
}
