use std::collections::{BTreeMap, HashMap};

use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::bridge;
use crate::diagnostics::{analyze_file, Diagnostic, DiagnosticSeverity};
use crate::tauri_api::{
    self, ApiError, DragDropPayload, FsChangedPayload, GitFileStatus, OpenedFolder, PtyExitPayload,
    PtyOutputPayload,
};
use crate::tree_state::TreeStore;

pub const MAX_RECENT_FOLDERS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toast {
    pub kind: ToastKind,
    pub message: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewEntryKind {
    File,
    Folder,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShellStatus {
    Idle,
    Starting,
    Running,
    Exited(Option<i32>),
    Failed(String),
}

impl ShellStatus {
    pub fn is_running(&self) -> bool {
        matches!(self, Self::Running)
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Starting => "starting",
            Self::Running => "running",
            Self::Exited(_) => "exited",
            Self::Failed(_) => "failed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetKind {
    Image,
    Video,
    Audio,
}

impl AssetKind {
    pub fn from_path(path: &str) -> Option<Self> {
        let name = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
        let extension = name.rsplit_once('.').map(|(_, ext)| ext)?;
        match extension {
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "ico" | "bmp" | "avif" => {
                Some(Self::Image)
            }
            "mp4" | "m4v" | "webm" | "mov" | "ogv" | "mkv" => Some(Self::Video),
            "mp3" | "wav" | "ogg" | "oga" | "m4a" | "aac" | "flac" => Some(Self::Audio),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Image => "Image",
            Self::Video => "Video",
            Self::Audio => "Audio",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorTab {
    pub path: String,
    pub name: String,
    pub content: String,
    pub original: String,
    pub dirty: bool,
    pub loading: bool,
    pub saving: bool,
    pub error: Option<String>,
    pub size: u64,
    pub asset_kind: Option<AssetKind>,
    /// Whether the tab is showing rendered markdown instead of the source.
    pub preview: bool,
}

impl EditorTab {
    fn loading(path: String) -> Self {
        let name = path.rsplit('/').next().unwrap_or(path.as_str()).to_owned();
        Self {
            path,
            name,
            content: String::new(),
            original: String::new(),
            dirty: false,
            loading: true,
            saving: false,
            error: None,
            size: 0,
            asset_kind: None,
            preview: false,
        }
    }

    fn asset(path: String, kind: AssetKind) -> Self {
        let name = path.rsplit('/').next().unwrap_or(path.as_str()).to_owned();
        Self {
            path,
            name,
            content: String::new(),
            original: String::new(),
            dirty: false,
            loading: false,
            saving: false,
            error: None,
            size: 0,
            asset_kind: Some(kind),
            preview: false,
        }
    }
}

#[derive(Clone, Copy)]
pub struct EditorStore {
    pub tabs: RwSignal<Vec<EditorTab>>,
    pub active_path: RwSignal<Option<String>>,
    pub active_tab: Memo<Option<EditorTab>>,
    pub cursor_line: RwSignal<u32>,
    pub cursor_col: RwSignal<u32>,
}

impl EditorStore {
    fn new() -> Self {
        let tabs: RwSignal<Vec<EditorTab>> = RwSignal::new(Vec::new());
        let active_path: RwSignal<Option<String>> = RwSignal::new(None);
        let active_tab = Memo::new(move |_| {
            let active = active_path.get()?;
            tabs.get()
                .into_iter()
                .find(|tab| tab.path.as_str() == active.as_str())
        });
        let cursor_line = RwSignal::new(1);
        let cursor_col = RwSignal::new(1);
        Self {
            tabs,
            active_path,
            active_tab,
            cursor_line,
            cursor_col,
        }
    }

    pub fn reset(self) {
        self.tabs.set(Vec::new());
        self.active_path.set(None);
        self.cursor_line.set(1);
        self.cursor_col.set(1);
    }

    pub fn has_dirty(self) -> bool {
        self.tabs.with(|tabs| tabs.iter().any(|tab| tab.dirty))
    }

    pub fn active_is_dirty(self) -> bool {
        self.active_tab
            .with(|tab| tab.as_ref().is_some_and(|tab| tab.dirty))
    }
}

#[derive(Clone, Copy)]
pub struct AppStore {
    pub folder: RwSignal<Option<OpenedFolder>>,
    pub recent_folders: RwSignal<Vec<String>>,
    pub last_folder: RwSignal<Option<String>>,
    pub shell_name: RwSignal<String>,
    pub busy: RwSignal<bool>,
    pub bootstrapped: RwSignal<bool>,
    pub toast: RwSignal<Option<Toast>>,
    pub toast_seq: RwSignal<u32>,
    pub tree: TreeStore,
    pub editor: EditorStore,
    pub sidebar_visible: RwSignal<bool>,
    pub terminal_maximized: RwSignal<bool>,
    pub session_id: RwSignal<Option<u64>>,
    pub ignored_session: RwSignal<Option<u64>>,
    pub shell_status: RwSignal<ShellStatus>,
    pub terminal_cols: RwSignal<u16>,
    pub terminal_rows: RwSignal<u16>,
    pub terminal_ready: RwSignal<bool>,
    pub alternate_screen: RwSignal<bool>,
    pub editor_revealed: RwSignal<bool>,
    pub recent_menu_open: RwSignal<bool>,
    pub drag_active: RwSignal<bool>,
    pub new_entry_kind: RwSignal<Option<NewEntryKind>>,
    pub new_entry_name: RwSignal<String>,
    pub creating_entry: RwSignal<bool>,
    pub git_files: RwSignal<BTreeMap<String, GitFileStatus>>,
    pub diagnostics: RwSignal<HashMap<String, Vec<Diagnostic>>>,
}

impl Default for AppStore {
    fn default() -> Self {
        Self::new()
    }
}

impl AppStore {
    pub fn new() -> Self {
        Self {
            folder: RwSignal::new(None),
            recent_folders: RwSignal::new(Vec::new()),
            last_folder: RwSignal::new(None),
            shell_name: RwSignal::new("shell".into()),
            busy: RwSignal::new(false),
            bootstrapped: RwSignal::new(false),
            toast: RwSignal::new(None),
            toast_seq: RwSignal::new(0),
            tree: TreeStore::new(),
            editor: EditorStore::new(),
            sidebar_visible: RwSignal::new(true),
            terminal_maximized: RwSignal::new(false),
            session_id: RwSignal::new(None),
            ignored_session: RwSignal::new(None),
            shell_status: RwSignal::new(ShellStatus::Idle),
            terminal_cols: RwSignal::new(80),
            terminal_rows: RwSignal::new(24),
            terminal_ready: RwSignal::new(false),
            alternate_screen: RwSignal::new(false),
            editor_revealed: RwSignal::new(false),
            recent_menu_open: RwSignal::new(false),
            drag_active: RwSignal::new(false),
            new_entry_kind: RwSignal::new(None),
            new_entry_name: RwSignal::new(String::new()),
            creating_entry: RwSignal::new(false),
            git_files: RwSignal::new(BTreeMap::new()),
            diagnostics: RwSignal::new(HashMap::new()),
        }
    }

    pub fn start(self) {
        spawn_local(async move {
            let s = self;
            if let Err(error) =
                tauri_api::listen::<PtyOutputPayload>("pty_output", move |payload| {
                    s.handle_pty_output(payload);
                })
                .await
            {
                tracing::warn!(%error, "could not listen for pty_output");
            }
            if let Err(error) = tauri_api::listen::<PtyExitPayload>("pty_exit", move |payload| {
                s.handle_pty_exit(payload);
            })
            .await
            {
                tracing::warn!(%error, "could not listen for pty_exit");
            }
            if let Err(error) =
                tauri_api::listen::<FsChangedPayload>("fs_changed", move |payload| {
                    s.handle_fs_changed(payload);
                })
                .await
            {
                tracing::warn!(%error, "could not listen for fs_changed");
            }
            let _ = tauri_api::listen_signal("tauri://drag-enter", move || {
                s.drag_active.set(true);
            })
            .await;
            let _ = tauri_api::listen_signal("tauri://drag-leave", move || {
                s.drag_active.set(false);
            })
            .await;
            let _ = tauri_api::listen::<DragDropPayload>("tauri://drag-drop", move |payload| {
                s.drag_active.set(false);
                if let Some(path) = payload.paths.into_iter().next() {
                    s.open_folder_flow(path);
                }
            })
            .await;

            match tauri_api::get_bootstrap().await {
                Ok(bootstrap) => {
                    s.shell_name.set(bootstrap.shell);
                    s.recent_folders.set(bootstrap.recent_folders);
                    s.last_folder.set(bootstrap.last_folder.clone());
                    s.bootstrapped.set(true);
                    if let Some(last) = bootstrap.last_folder {
                        if let Err(error) = s.open_folder_inner(last, false).await {
                            s.show_toast(ToastKind::Error, error.message);
                        }
                    }
                }
                Err(error) => {
                    s.bootstrapped.set(true);
                    s.show_toast(ToastKind::Error, error.message);
                }
            }
        });
    }

    pub fn show_toast(self, kind: ToastKind, message: impl Into<String>) {
        let sequence = self.toast_seq.get_untracked().wrapping_add(1);
        self.toast_seq.set(sequence);
        self.toast.set(Some(Toast {
            kind,
            message: message.into(),
        }));
        if let Some(window) = web_sys::window() {
            let callback = Closure::once_into_js(move || {
                if self.toast_seq.get_untracked() == sequence {
                    self.toast.set(None);
                }
            });
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.unchecked_ref(),
                5000,
            );
        }
    }

    pub fn dismiss_toast(self) {
        self.toast_seq
            .update(|value| *value = value.wrapping_add(1));
        self.toast.set(None);
    }

    pub fn pick_folder_flow(self) {
        spawn_local(async move {
            match tauri_api::pick_folder().await {
                Ok(Some(path)) => {
                    if let Err(error) = self.open_folder_inner(path, true).await {
                        self.show_toast(ToastKind::Error, error.message);
                    }
                }
                Ok(None) => {}
                Err(error) => self.show_toast(ToastKind::Error, error.message),
            }
        });
    }

    pub fn open_folder_flow(self, path: String) {
        spawn_local(async move {
            if let Err(error) = self.open_folder_inner(path, true).await {
                self.show_toast(ToastKind::Error, error.message);
            }
        });
    }

    pub fn reopen_last_folder(self) {
        let target = self
            .last_folder
            .get_untracked()
            .or_else(|| self.recent_folders.get_untracked().into_iter().next());
        match target {
            Some(path) => self.open_folder_flow(path),
            None => self.show_toast(ToastKind::Info, "no recent folder yet"),
        }
    }

    pub async fn open_folder_inner(self, path: String, guard_dirty: bool) -> Result<(), ApiError> {
        if guard_dirty && !self.confirm_discard_all_edits() {
            return Ok(());
        }
        if self.busy.get_untracked() {
            return Ok(());
        }
        self.busy.set(true);
        self.recent_menu_open.set(false);
        let previous_folder_open = self.folder.get_untracked().is_some();
        let previous_session = self.session_id.get_untracked();
        // Opening a folder shuts down the previous shell on the backend. Mark
        // that session as ignored *before* the call so its exit event cannot be
        // mistaken for the user quitting the shell and close the window.
        if let Some(old_session) = previous_session {
            self.ignored_session.set(Some(old_session));
        }
        let result = tauri_api::open_folder(&path).await;
        match result {
            Ok(folder) => {
                self.session_id.set(None);
                self.shell_status.set(ShellStatus::Idle);
                if previous_folder_open || previous_session.is_some() {
                    bridge::reset_terminal();
                }
                self.alternate_screen.set(false);
                self.editor_revealed.set(false);
                self.terminal_maximized.set(false);
                self.new_entry_kind.set(None);
                self.new_entry_name.set(String::new());
                self.creating_entry.set(false);
                self.editor.reset();
                self.diagnostics.set(HashMap::new());
                self.git_files.set(folder.git_files.clone());
                self.shell_name.set(folder.shell.clone());
                self.last_folder.set(Some(folder.root.clone()));
                let root_for_recent = folder.root.clone();
                self.recent_folders.update(|folders| {
                    folders.retain(|entry| entry != &root_for_recent);
                    folders.insert(0, root_for_recent);
                    folders.truncate(MAX_RECENT_FOLDERS);
                });
                self.folder.set(Some(folder.clone()));
                self.tree.reset_for(folder.root.clone());
                self.tree.spawn_load_root();
                if self.terminal_ready.get_untracked() {
                    let s = self;
                    spawn_local(async move {
                        if let Err(error) = s.start_shell().await {
                            s.show_toast(ToastKind::Error, error.message);
                        }
                    });
                }
                self.busy.set(false);
                Ok(())
            }
            Err(error) => {
                // The backend only fails before replacing the old session, so
                // it is still alive and should keep receiving output.
                if previous_session.is_some()
                    && self.ignored_session.get_untracked() == previous_session
                {
                    self.ignored_session.set(None);
                }
                self.busy.set(false);
                Err(error)
            }
        }
    }

    pub fn on_terminal_ready(self) {
        self.terminal_ready.set(true);
    }

    pub fn on_terminal_resize(self, cols: u16, rows: u16) {
        self.terminal_cols.set(cols);
        self.terminal_rows.set(rows);
        if let Some(id) = self.session_id.get_untracked() {
            spawn_local(async move {
                if let Err(error) = tauri_api::resize_pty(id, cols, rows).await {
                    tracing::debug!(%error, "pty resize failed");
                }
            });
        } else if self.folder.get_untracked().is_some()
            && matches!(self.shell_status.get_untracked(), ShellStatus::Idle)
        {
            spawn_local(async move {
                if let Err(error) = self.start_shell().await {
                    self.show_toast(ToastKind::Error, error.message);
                }
            });
        }
    }

    pub fn on_alternate_screen(self, alternate: bool) {
        self.alternate_screen.set(alternate);
        self.editor_revealed.set(false);
        if alternate {
            bridge::focus_terminal();
        }
    }

    /// The editor is hidden only while a terminal app owns the whole workspace.
    pub fn editor_visible(self) -> bool {
        !self.terminal_maximized.get()
            && (!self.alternate_screen.get() || self.editor_revealed.get())
    }

    /// Whether the terminal pane currently fills the workspace.
    pub fn terminal_full(self) -> bool {
        self.terminal_maximized.get()
            || (self.alternate_screen.get() && !self.editor_revealed.get())
    }

    pub async fn start_shell(self) -> Result<(), ApiError> {
        match self.shell_status.get_untracked() {
            ShellStatus::Starting | ShellStatus::Running => return Ok(()),
            ShellStatus::Idle | ShellStatus::Exited(_) | ShellStatus::Failed(_) => {}
        }
        let Some(folder) = self.folder.get_untracked() else {
            return Ok(());
        };
        self.shell_status.set(ShellStatus::Starting);
        let cols = self.terminal_cols.get_untracked();
        let rows = self.terminal_rows.get_untracked();
        match tauri_api::spawn_shell(&folder.root, cols, rows).await {
            Ok(id) => {
                let current_root = self.folder.get_untracked().map(|current| current.root);
                if current_root.as_deref() != Some(folder.root.as_str()) {
                    let _ = tauri_api::kill_pty(id).await;
                    return Ok(());
                }
                self.session_id.set(Some(id));
                self.shell_status.set(ShellStatus::Running);
                bridge::focus_terminal();
                Ok(())
            }
            Err(error) => {
                self.shell_status
                    .set(ShellStatus::Failed(error.message.clone()));
                Err(error)
            }
        }
    }

    pub fn restart_shell(self) {
        spawn_local(async move {
            if let Some(old) = self.session_id.get_untracked() {
                self.ignored_session.set(Some(old));
            }
            self.session_id.set(None);
            self.shell_status.set(ShellStatus::Idle);
            bridge::reset_terminal();
            self.alternate_screen.set(false);
            self.editor_revealed.set(false);
            if let Err(error) = self.start_shell().await {
                self.show_toast(ToastKind::Error, error.message);
            }
        });
    }

    fn handle_pty_output(self, payload: PtyOutputPayload) {
        if self.ignored_session.get_untracked() == Some(payload.session_id) {
            return;
        }
        let current = self.session_id.get_untracked();
        let accept = match current {
            Some(id) => id == payload.session_id,
            None => matches!(self.shell_status.get_untracked(), ShellStatus::Starting),
        };
        if accept {
            bridge::write_base64(&payload.data);
        }
    }

    fn handle_pty_exit(self, payload: PtyExitPayload) {
        if self.ignored_session.get_untracked() == Some(payload.session_id) {
            return;
        }
        if self.session_id.get_untracked() == Some(payload.session_id) {
            self.ignored_session.set(Some(payload.session_id));
            self.session_id.set(None);
            self.shell_status.set(ShellStatus::Exited(payload.code));
            crate::bridge::close_window();
        }
    }

    fn handle_fs_changed(self, payload: FsChangedPayload) {
        if self.busy.get_untracked() {
            return;
        }
        let refresh_git = payload.git_changed || !payload.dirs.is_empty();
        self.tree.refresh_dirs(payload.dirs);
        if refresh_git {
            self.refresh_git_status();
        }
    }

    pub fn refresh_git_status(self) {
        if self.folder.get_untracked().is_none() {
            return;
        }
        spawn_local(async move {
            match tauri_api::git_status().await {
                Ok(info) => {
                    self.git_files.set(info.files);
                    self.folder.update(|folder| {
                        if let Some(folder) = folder {
                            folder.git_branch = info.branch;
                            folder.git_dirty = info.dirty;
                        }
                    });
                }
                Err(error) => tracing::debug!(%error, "git status refresh failed"),
            }
        });
    }

    pub fn set_diagnostics(self, path: String, diagnostics: Vec<Diagnostic>) {
        self.diagnostics.update(|map| {
            if diagnostics.is_empty() {
                map.remove(&path);
            } else {
                map.insert(path, diagnostics);
            }
        });
    }

    pub fn send_raw_input(self, base64_data: String) {
        let Some(id) = self.session_id.get_untracked() else {
            return;
        };
        spawn_local(async move {
            if let Err(error) = tauri_api::write_pty(id, &base64_data).await {
                tracing::debug!(%error, "pty write failed");
            }
        });
    }

    pub fn start_new_entry(self, kind: NewEntryKind) {
        self.new_entry_name.set(String::new());
        self.new_entry_kind.set(Some(kind));
    }

    pub fn cancel_new_entry(self) {
        if self.creating_entry.get_untracked() {
            return;
        }
        self.new_entry_kind.set(None);
        self.new_entry_name.set(String::new());
    }

    pub fn submit_new_entry(self) {
        if self.creating_entry.get_untracked() {
            return;
        }
        let Some(kind) = self.new_entry_kind.get_untracked() else {
            return;
        };
        let name = self.new_entry_name.get_untracked().trim().to_owned();
        if name.is_empty() {
            self.show_toast(ToastKind::Warning, "enter a name");
            return;
        }
        let Some(folder) = self.folder.get_untracked() else {
            return;
        };
        self.creating_entry.set(true);
        spawn_local(async move {
            let is_dir = matches!(kind, NewEntryKind::Folder);
            match tauri_api::create_entry(&folder.root, &name, is_dir).await {
                Ok(entry) => {
                    self.creating_entry.set(false);
                    self.new_entry_kind.set(None);
                    self.new_entry_name.set(String::new());
                    self.tree.spawn_load_root();
                    if !entry.is_dir {
                        self.open_file(entry.path);
                    }
                }
                Err(error) => {
                    self.creating_entry.set(false);
                    self.show_toast(ToastKind::Error, error.message);
                }
            }
        });
    }

    pub fn open_file(self, path: String) {
        self.editor_revealed.set(true);
        let exists = self
            .editor
            .tabs
            .with_untracked(|tabs| tabs.iter().any(|tab| tab.path == path));
        if exists {
            self.editor.active_path.set(Some(path));
            self.terminal_maximized.set(false);
            self.editor.cursor_line.set(1);
            self.editor.cursor_col.set(1);
            return;
        }
        if let Some(kind) = AssetKind::from_path(&path) {
            let tab = EditorTab::asset(path.clone(), kind);
            self.editor.tabs.update(|tabs| tabs.push(tab));
            self.editor.active_path.set(Some(path));
            self.terminal_maximized.set(false);
            self.editor.cursor_line.set(1);
            self.editor.cursor_col.set(1);
            return;
        }
        spawn_local(async move {
            let exists = self
                .editor
                .tabs
                .with_untracked(|tabs| tabs.iter().any(|tab| tab.path == path));
            if exists {
                self.editor.active_path.set(Some(path));
                self.terminal_maximized.set(false);
                self.editor.cursor_line.set(1);
                self.editor.cursor_col.set(1);
                return;
            }
            let tab = EditorTab::loading(path.clone());
            self.editor.tabs.update(|tabs| tabs.push(tab));
            self.editor.active_path.set(Some(path.clone()));
            self.terminal_maximized.set(false);
            self.editor.cursor_line.set(1);
            self.editor.cursor_col.set(1);
            match tauri_api::read_file(&path).await {
                Ok(file) => {
                    let diagnostics = analyze_file(&file.path, &file.content);
                    let mut active_path = None;
                    self.editor.tabs.update(|tabs| {
                        if let Some(tab) = tabs.iter_mut().find(|tab| tab.path == path) {
                            tab.path = file.path.clone();
                            tab.name = file
                                .path
                                .rsplit('/')
                                .next()
                                .unwrap_or(file.path.as_str())
                                .to_owned();
                            tab.content = file.content.clone();
                            tab.original = file.content;
                            tab.size = file.size;
                            tab.loading = false;
                            tab.saving = false;
                            tab.dirty = false;
                            tab.error = None;
                            active_path = Some(tab.path.clone());
                        }
                    });
                    self.set_diagnostics(file.path.clone(), diagnostics);
                    if self.editor.active_path.get_untracked().as_deref() == Some(path.as_str()) {
                        if let Some(updated) = active_path {
                            self.editor.active_path.set(Some(updated));
                        }
                    }
                }
                Err(error) => {
                    self.editor.tabs.update(|tabs| {
                        if let Some(tab) = tabs.iter_mut().find(|tab| tab.path == path) {
                            tab.loading = false;
                            tab.error = Some(error.message.clone());
                        }
                    });
                    self.set_diagnostics(
                        path.clone(),
                        vec![Diagnostic {
                            severity: DiagnosticSeverity::Error,
                            line: 0,
                            column: 0,
                            message: error.message.clone(),
                        }],
                    );
                    self.show_toast(ToastKind::Error, error.message);
                }
            }
        });
    }

    pub fn activate_tab(self, path: String) {
        self.editor_revealed.set(true);
        self.editor.active_path.set(Some(path));
        self.terminal_maximized.set(false);
        self.editor.cursor_line.set(1);
        self.editor.cursor_col.set(1);
    }

    /// Whether the active tab is a markdown file that can be previewed.
    pub fn active_tab_is_markdown(self) -> bool {
        self.editor.active_tab.with_untracked(|tab| {
            tab.as_ref()
                .is_some_and(|tab| crate::markdown::is_markdown_path(&tab.path))
        })
    }

    /// Flip the active markdown tab between source and rendered preview.
    pub fn toggle_preview(self) {
        let Some(active) = self.editor.active_path.get_untracked() else {
            return;
        };
        let mut toggled = false;
        let mut is_markdown = false;
        self.editor.tabs.update(|tabs| {
            if let Some(tab) = tabs.iter_mut().find(|tab| tab.path == active) {
                is_markdown = crate::markdown::is_markdown_path(&tab.path);
                if is_markdown && !tab.loading && tab.error.is_none() {
                    tab.preview = !tab.preview;
                    toggled = true;
                }
            }
        });
        if is_markdown && !toggled {
            self.show_toast(ToastKind::Info, "preview is not ready yet");
        }
    }

    pub fn close_tab(self, path: String) {
        let Some(tab) = self
            .editor
            .tabs
            .with_untracked(|tabs| tabs.iter().find(|tab| tab.path == path).cloned())
        else {
            return;
        };
        if tab.dirty && !confirm(&format!("Close {} without saving your changes?", tab.name)) {
            return;
        }
        let was_active = self.editor.active_path.get_untracked().as_deref() == Some(path.as_str());
        let mut next_active: Option<String> = None;
        let mut removed = false;
        self.editor.tabs.update(|tabs| {
            if let Some(index) = tabs.iter().position(|tab| tab.path == path) {
                tabs.remove(index);
                removed = true;
                if was_active {
                    if tabs.is_empty() {
                        next_active = None;
                    } else {
                        let next_index = index.min(tabs.len() - 1);
                        next_active = Some(tabs[next_index].path.clone());
                    }
                }
            }
        });
        if removed {
            self.diagnostics.update(|map| {
                map.remove(&path);
            });
        }
        if removed && was_active {
            self.editor.active_path.set(next_active);
            self.editor.cursor_line.set(1);
            self.editor.cursor_col.set(1);
        }
    }

    pub fn set_editor_content(self, value: String) {
        let Some(active) = self.editor.active_path.get_untracked() else {
            return;
        };
        let diagnostics = analyze_file(&active, &value);
        self.editor.tabs.update(|tabs| {
            if let Some(tab) = tabs.iter_mut().find(|tab| tab.path == active) {
                tab.dirty = value != tab.original;
                tab.content = value;
            }
        });
        self.set_diagnostics(active, diagnostics);
    }

    pub fn save_file(self) {
        let Some(active) = self.editor.active_path.get_untracked() else {
            return;
        };
        let Some(tab) = self
            .editor
            .tabs
            .with_untracked(|tabs| tabs.iter().find(|tab| tab.path == active).cloned())
        else {
            return;
        };
        if tab.loading || tab.saving || tab.error.is_some() || !tab.dirty {
            return;
        }
        let path = tab.path;
        let content = tab.content;
        self.editor.tabs.update(|tabs| {
            if let Some(tab) = tabs.iter_mut().find(|tab| tab.path == path) {
                tab.saving = true;
            }
        });
        spawn_local(async move {
            match tauri_api::write_file(&path, &content).await {
                Ok(saved) => {
                    let saved_content = content.clone();
                    self.editor.tabs.update(|tabs| {
                        if let Some(tab) = tabs.iter_mut().find(|tab| tab.path == path) {
                            tab.saving = false;
                            tab.size = saved.size;
                            tab.original = saved_content;
                            tab.dirty = tab.content != content;
                            tab.error = None;
                        }
                    });
                }
                Err(error) => {
                    self.editor.tabs.update(|tabs| {
                        if let Some(tab) = tabs.iter_mut().find(|tab| tab.path == path) {
                            tab.saving = false;
                        }
                    });
                    self.show_toast(ToastKind::Error, error.message);
                }
            }
        });
    }

    pub fn confirm_discard_all_edits(self) -> bool {
        if !self.editor.has_dirty() {
            return true;
        }
        confirm("Discard unsaved changes in the open files?")
    }

    pub fn set_cursor(self, line: u32, col: u32) {
        self.editor.cursor_line.set(line);
        self.editor.cursor_col.set(col);
    }

    pub fn toggle_sidebar(self) {
        self.sidebar_visible.update(|visible| *visible = !*visible);
    }

    pub fn toggle_terminal_maximized(self) {
        self.terminal_maximized
            .update(|maximized| *maximized = !*maximized);
    }

    pub fn focus_terminal_shortcut(self) {
        if self.folder.get_untracked().is_some() {
            bridge::focus_terminal();
        }
    }

    pub fn clear_terminal_shortcut(self) {
        if self.alternate_screen.get_untracked() {
            return;
        }
        bridge::clear_terminal();
    }
}

fn confirm(message: &str) -> bool {
    web_sys::window()
        .and_then(|window| window.confirm_with_message(message).ok())
        .unwrap_or(true)
}
