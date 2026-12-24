use std::collections::{BTreeMap, HashMap};

use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::bridge;
use crate::diagnostics::{analyze_file, Diagnostic, DiagnosticSeverity};
use crate::layout::{LayoutState, RegionId};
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

/// Inline rename in the explorer tree. The path signal changes only when the
/// row being renamed changes, so typing does not re-render every row.
#[derive(Clone, Copy)]
pub struct RenameState {
    pub path: RwSignal<Option<String>>,
    pub value: RwSignal<String>,
    pub busy: RwSignal<bool>,
}

impl RenameState {
    fn new() -> Self {
        Self {
            path: RwSignal::new(None),
            value: RwSignal::new(String::new()),
            busy: RwSignal::new(false),
        }
    }
}

/// Which view the left sidebar is showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarView {
    Explorer,
    Search,
}

/// A match clicked in the search panel, waiting for its file to load.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingReveal {
    pub path: String,
    pub start: usize,
    pub end: usize,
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

/// One xterm surface with its own shell session inside the terminal panel.
///
/// Splits are stored as a list of these; each field is a signal so adding or
/// removing a split never re-renders the other terminals.
#[derive(Clone, Copy)]
pub struct TerminalPane {
    pub key: u32,
    pub session_id: RwSignal<Option<u64>>,
    pub status: RwSignal<ShellStatus>,
    pub cols: RwSignal<u16>,
    pub rows: RwSignal<u16>,
    /// True once xterm has mounted for this split.
    pub ready: RwSignal<bool>,
    /// Whether this terminal currently shows a full-screen app.
    pub alternate: RwSignal<bool>,
}

impl TerminalPane {
    fn new(key: u32, cols: u16, rows: u16) -> Self {
        Self {
            key,
            session_id: RwSignal::new(None),
            status: RwSignal::new(ShellStatus::Idle),
            cols: RwSignal::new(cols),
            rows: RwSignal::new(rows),
            ready: RwSignal::new(false),
            alternate: RwSignal::new(false),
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

/// Find and replace state for the editor's search widget.
#[derive(Clone, Copy)]
pub struct FindState {
    pub open: RwSignal<bool>,
    /// Whether the replace box is expanded below the find box.
    pub replace: RwSignal<bool>,
    pub query: RwSignal<String>,
    pub replacement: RwSignal<String>,
    /// Index of the match that is currently focused.
    pub index: RwSignal<usize>,
    /// Bumped whenever the find input should be focused and selected.
    pub focus_seq: RwSignal<u32>,
    /// Bumped when the focused match should be scrolled into view.
    pub reveal: RwSignal<u32>,
}

impl FindState {
    fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            replace: RwSignal::new(false),
            query: RwSignal::new(String::new()),
            replacement: RwSignal::new(String::new()),
            index: RwSignal::new(0),
            focus_seq: RwSignal::new(0),
            reveal: RwSignal::new(0),
        }
    }

    fn reset(self) {
        self.open.set(false);
        self.replace.set(false);
        self.query.set(String::new());
        self.replacement.set(String::new());
        self.index.set(0);
    }
}

#[derive(Clone, Copy)]
pub struct EditorStore {
    pub tabs: RwSignal<Vec<EditorTab>>,
    pub active_path: RwSignal<Option<String>>,
    pub active_tab: Memo<Option<EditorTab>>,
    pub cursor_line: RwSignal<u32>,
    pub cursor_col: RwSignal<u32>,
    pub find: FindState,
}

/// State for the project-wide search panel in the sidebar.
#[derive(Clone, Copy)]
pub struct SearchState {
    pub query: RwSignal<String>,
    pub replace: RwSignal<String>,
    pub results: RwSignal<Option<tauri_api::SearchResult>>,
    pub searching: RwSignal<bool>,
    pub error: RwSignal<Option<String>>,
    /// Guards against out-of-order responses while typing.
    pub seq: RwSignal<u32>,
    /// Bumped whenever the search input should be focused.
    pub focus_seq: RwSignal<u32>,
}

impl SearchState {
    fn new() -> Self {
        Self {
            query: RwSignal::new(String::new()),
            replace: RwSignal::new(String::new()),
            results: RwSignal::new(None),
            searching: RwSignal::new(false),
            error: RwSignal::new(None),
            seq: RwSignal::new(0),
            focus_seq: RwSignal::new(0),
        }
    }

    fn reset(self) {
        self.query.set(String::new());
        self.replace.set(String::new());
        self.results.set(None);
        self.searching.set(false);
        self.error.set(None);
    }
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
            find: FindState::new(),
        }
    }

    pub fn reset(self) {
        self.tabs.set(Vec::new());
        self.active_path.set(None);
        self.cursor_line.set(1);
        self.cursor_col.set(1);
        self.find.reset();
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
    pub search: SearchState,
    pub sidebar_view: RwSignal<SidebarView>,
    pub pending_reveal: RwSignal<Option<PendingReveal>>,
    pub sidebar_visible: RwSignal<bool>,
    pub terminal_maximized: RwSignal<bool>,
    /// Terminal splits, left to right. Always at least one.
    pub terminals: RwSignal<Vec<TerminalPane>>,
    /// Key of the split that owns keyboard focus and the header actions.
    pub active_terminal: RwSignal<u32>,
    pub next_terminal_key: RwSignal<u32>,
    /// Sessions whose exit events should be ignored (folder switches, closes).
    pub ignored_sessions: RwSignal<Vec<u64>>,
    pub alternate_screen: RwSignal<bool>,
    pub editor_revealed: RwSignal<bool>,
    pub recent_menu_open: RwSignal<bool>,
    pub drag_active: RwSignal<bool>,
    pub new_entry_kind: RwSignal<Option<NewEntryKind>>,
    pub new_entry_name: RwSignal<String>,
    pub creating_entry: RwSignal<bool>,
    pub rename: RenameState,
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
            search: SearchState::new(),
            sidebar_view: RwSignal::new(SidebarView::Explorer),
            pending_reveal: RwSignal::new(None),
            sidebar_visible: RwSignal::new(true),
            terminal_maximized: RwSignal::new(false),
            terminals: RwSignal::new(vec![TerminalPane::new(1, 80, 24)]),
            active_terminal: RwSignal::new(1),
            next_terminal_key: RwSignal::new(2),
            ignored_sessions: RwSignal::new(Vec::new()),
            alternate_screen: RwSignal::new(false),
            editor_revealed: RwSignal::new(false),
            recent_menu_open: RwSignal::new(false),
            drag_active: RwSignal::new(false),
            new_entry_kind: RwSignal::new(None),
            new_entry_name: RwSignal::new(String::new()),
            creating_entry: RwSignal::new(false),
            rename: RenameState::new(),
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
        let previous_sessions: Vec<u64> = self.terminals.with_untracked(|panes| {
            panes
                .iter()
                .filter_map(|pane| pane.session_id.get_untracked())
                .collect()
        });
        // Opening a folder shuts down every shell on the backend. Mark them as
        // ignored *before* the call so their exit events cannot be mistaken for
        // the user quitting the shell and close the window.
        for id in &previous_sessions {
            self.ignore_session(*id);
        }
        let result = tauri_api::open_folder(&path).await;
        match result {
            Ok(folder) => {
                self.reset_terminals();
                self.editor_revealed.set(false);
                self.terminal_maximized.set(false);
                self.new_entry_kind.set(None);
                self.new_entry_name.set(String::new());
                self.creating_entry.set(false);
                self.rename.path.set(None);
                self.editor.reset();
                self.search.reset();
                self.pending_reveal.set(None);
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
                let ready: Vec<u32> = self.terminals.with_untracked(|panes| {
                    panes
                        .iter()
                        .filter(|pane| pane.ready.get_untracked())
                        .map(|pane| pane.key)
                        .collect()
                });
                for key in ready {
                    let s = self;
                    spawn_local(async move {
                        if let Err(error) = s.start_shell(key).await {
                            s.show_toast(ToastKind::Error, error.message);
                        }
                    });
                }
                self.busy.set(false);
                Ok(())
            }
            Err(error) => {
                // The backend only fails before replacing the old sessions, so
                // they are still alive and should keep receiving output.
                for id in previous_sessions {
                    self.unignore_session(id);
                }
                self.busy.set(false);
                Err(error)
            }
        }
    }

    /// The split with the given key, if it is still open.
    pub fn pane(self, key: u32) -> Option<TerminalPane> {
        self.terminals
            .with_untracked(|panes| panes.iter().find(|pane| pane.key == key).copied())
    }

    pub fn active_pane(self) -> Option<TerminalPane> {
        let key = self.active_terminal.get_untracked();
        self.pane(key)
    }

    pub fn pane_count(self) -> usize {
        self.terminals.with(Vec::len)
    }

    /// Add a terminal split beside the existing ones and focus it.
    pub fn split_terminal(self) {
        let key = self.next_terminal_key.get_untracked();
        self.next_terminal_key.set(key.wrapping_add(1));
        let (cols, rows) = self
            .active_pane()
            .map(|pane| (pane.cols.get_untracked(), pane.rows.get_untracked()))
            .unwrap_or((80, 24));
        self.terminals
            .update(|panes| panes.push(TerminalPane::new(key, cols, rows)));
        self.set_active_terminal(key);
    }

    /// Close the focused split and stop its shell, keeping at least one split.
    pub fn close_active_terminal(self) {
        if self.pane_count() <= 1 {
            return;
        }
        let key = self.active_terminal.get_untracked();
        let Some(pane) = self.pane(key) else {
            return;
        };
        if let Some(id) = pane.session_id.get_untracked() {
            self.ignore_session(id);
            spawn_local(async move {
                let _ = tauri_api::kill_pty(id).await;
            });
        }
        self.remove_terminal(key);
    }

    /// Focus one split and mirror its full-screen state to the workbench.
    pub fn set_active_terminal(self, key: u32) {
        self.active_terminal.set(key);
        let alternate = self
            .pane(key)
            .map(|pane| pane.alternate.get_untracked())
            .unwrap_or(false);
        self.apply_alternate(alternate);
    }

    fn apply_alternate(self, alternate: bool) {
        self.alternate_screen.set(alternate);
        self.editor_revealed.set(false);
        if alternate {
            bridge::focus_terminal(self.active_terminal.get_untracked());
        }
    }

    pub fn on_terminal_ready(self, key: u32) {
        if self.active_terminal.get_untracked() == key {
            bridge::focus_terminal(key);
        }
    }

    pub fn on_terminal_resize(self, key: u32, cols: u16, rows: u16) {
        let Some(pane) = self.pane(key) else {
            return;
        };
        pane.cols.set(cols);
        pane.rows.set(rows);
        if let Some(id) = pane.session_id.get_untracked() {
            spawn_local(async move {
                if let Err(error) = tauri_api::resize_pty(id, cols, rows).await {
                    tracing::debug!(%error, "pty resize failed");
                }
            });
        } else if self.folder.get_untracked().is_some()
            && matches!(pane.status.get_untracked(), ShellStatus::Idle)
        {
            spawn_local(async move {
                if let Err(error) = self.start_shell(key).await {
                    self.show_toast(ToastKind::Error, error.message);
                }
            });
        }
    }

    pub fn on_alternate_screen(self, key: u32, alternate: bool) {
        let Some(pane) = self.pane(key) else {
            return;
        };
        pane.alternate.set(alternate);
        if self.active_terminal.get_untracked() == key {
            self.apply_alternate(alternate);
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

    pub async fn start_shell(self, key: u32) -> Result<(), ApiError> {
        let Some(pane) = self.pane(key) else {
            return Ok(());
        };
        match pane.status.get_untracked() {
            ShellStatus::Starting | ShellStatus::Running => return Ok(()),
            ShellStatus::Idle | ShellStatus::Exited(_) | ShellStatus::Failed(_) => {}
        }
        let Some(folder) = self.folder.get_untracked() else {
            return Ok(());
        };
        pane.status.set(ShellStatus::Starting);
        let cols = pane.cols.get_untracked();
        let rows = pane.rows.get_untracked();
        match tauri_api::spawn_shell(&folder.root, cols, rows, key).await {
            Ok(id) => {
                let still_open = self.pane(key).is_some();
                let current_root = self.folder.get_untracked().map(|current| current.root);
                if !still_open || current_root.as_deref() != Some(folder.root.as_str()) {
                    self.ignore_session(id);
                    let _ = tauri_api::kill_pty(id).await;
                    return Ok(());
                }
                let Some(pane) = self.pane(key) else {
                    return Ok(());
                };
                pane.session_id.set(Some(id));
                pane.status.set(ShellStatus::Running);
                if self.active_terminal.get_untracked() == key {
                    bridge::focus_terminal(key);
                }
                Ok(())
            }
            Err(error) => {
                if let Some(pane) = self.pane(key) {
                    pane.status.set(ShellStatus::Failed(error.message.clone()));
                }
                Err(error)
            }
        }
    }

    pub fn restart_shell(self, key: u32) {
        spawn_local(async move {
            let Some(pane) = self.pane(key) else {
                return;
            };
            if let Some(old) = pane.session_id.get_untracked() {
                self.ignore_session(old);
                let _ = tauri_api::kill_pty(old).await;
            }
            pane.session_id.set(None);
            pane.status.set(ShellStatus::Idle);
            bridge::reset_terminal(key);
            pane.alternate.set(false);
            if self.active_terminal.get_untracked() == key {
                self.apply_alternate(false);
            }
            if let Err(error) = self.start_shell(key).await {
                self.show_toast(ToastKind::Error, error.message);
            }
        });
    }

    fn ignore_session(self, id: u64) {
        self.ignored_sessions.update(|ids| {
            if !ids.contains(&id) {
                ids.push(id);
            }
        });
    }

    fn unignore_session(self, id: u64) {
        self.ignored_sessions
            .update(|ids| ids.retain(|ignored| *ignored != id));
    }

    fn is_ignored(self, id: u64) -> bool {
        self.ignored_sessions
            .with_untracked(|ids| ids.contains(&id))
    }

    /// Clear every split after a folder switch. The backend killed the old
    /// shells, so each pane starts fresh and spawns again on demand.
    fn reset_terminals(self) {
        self.terminals.with_untracked(|panes| {
            for pane in panes {
                pane.session_id.set(None);
                pane.status.set(ShellStatus::Idle);
                pane.alternate.set(false);
                bridge::reset_terminal(pane.key);
            }
        });
        self.apply_alternate(false);
    }

    fn remove_terminal(self, key: u32) {
        bridge::dispose_terminal(key);
        let was_active = self.active_terminal.get_untracked() == key;
        let mut next = None;
        self.terminals.update(|panes| {
            if let Some(index) = panes.iter().position(|pane| pane.key == key) {
                panes.remove(index);
                next = panes
                    .get(index.min(panes.len().saturating_sub(1)))
                    .map(|pane| pane.key);
            }
        });
        if was_active {
            if let Some(next) = next {
                self.set_active_terminal(next);
            }
        }
    }

    fn handle_pty_output(self, payload: PtyOutputPayload) {
        if self.is_ignored(payload.session_id) {
            return;
        }
        let Some(pane) = self.pane(payload.pane_key) else {
            return;
        };
        match pane.session_id.get_untracked() {
            Some(id) if id != payload.session_id => return,
            Some(_) => {}
            // Output can arrive before the spawn response; the pane key in the
            // payload makes the association exact.
            None => pane.session_id.set(Some(payload.session_id)),
        }
        bridge::write_base64(payload.pane_key, &payload.data);
    }

    fn handle_pty_exit(self, payload: PtyExitPayload) {
        if self.is_ignored(payload.session_id) {
            self.unignore_session(payload.session_id);
            return;
        }
        let Some(pane) = self.pane(payload.pane_key) else {
            return;
        };
        match pane.session_id.get_untracked() {
            Some(id) if id != payload.session_id => return,
            Some(_) => {}
            None if matches!(pane.status.get_untracked(), ShellStatus::Starting) => {}
            None => return,
        }
        pane.session_id.set(None);
        pane.status.set(ShellStatus::Exited(payload.code));
        // Keep the terminal-first behavior for the last shell, and just close
        // the split when others remain.
        if self.pane_count() <= 1 {
            crate::bridge::close_window();
            return;
        }
        self.remove_terminal(payload.pane_key);
        spawn_local(async move {
            let _ = tauri_api::kill_pty(payload.session_id).await;
        });
    }

    fn handle_fs_changed(self, payload: FsChangedPayload) {
        if self.busy.get_untracked() {
            return;
        }
        self.reload_changed_tabs(payload.files);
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

    pub fn send_raw_input(self, key: u32, base64_data: String) {
        let Some(id) = self
            .pane(key)
            .and_then(|pane| pane.session_id.get_untracked())
        else {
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

    pub fn start_rename(self, path: String, name: String) {
        self.rename.busy.set(false);
        self.rename.value.set(name);
        self.rename.path.set(Some(path));
    }

    pub fn set_rename_value(self, value: String) {
        self.rename.value.set(value);
    }

    pub fn cancel_rename(self) {
        if self.rename.busy.get_untracked() {
            return;
        }
        self.rename.path.set(None);
    }

    pub fn submit_rename(self) {
        let Some(path) = self.rename.path.get_untracked() else {
            return;
        };
        if self.rename.busy.get_untracked() {
            return;
        }
        let new_name = self.rename.value.get_untracked().trim().to_owned();
        let old_name = path.rsplit('/').next().unwrap_or_default().to_owned();
        if new_name.is_empty() {
            self.show_toast(ToastKind::Warning, "enter a name");
            return;
        }
        if new_name == old_name {
            self.rename.path.set(None);
            return;
        }
        self.rename.busy.set(true);
        spawn_local(async move {
            match tauri_api::rename_entry(&path, &new_name).await {
                Ok(renamed) => {
                    self.rename.busy.set(false);
                    self.rename.path.set(None);
                    self.apply_renamed_path(&renamed);
                    let parent = renamed
                        .path
                        .rsplit_once('/')
                        .map(|(parent, _)| parent.to_owned())
                        .unwrap_or_default();
                    self.tree.refresh_dirs(vec![parent]);
                }
                Err(error) => {
                    self.rename.busy.set(false);
                    self.show_toast(ToastKind::Error, error.message);
                }
            }
        });
    }

    /// Move open tabs and diagnostics over to the renamed path.
    fn apply_renamed_path(self, renamed: &tauri_api::RenamedEntry) {
        let old = renamed.old_path.clone();
        let new = renamed.path.clone();
        let prefix = format!("{old}/");
        let move_path = |path: &str| -> Option<String> {
            if path == old {
                return Some(new.clone());
            }
            if renamed.is_dir {
                if let Some(suffix) = path.strip_prefix(&prefix) {
                    return Some(format!("{new}/{suffix}"));
                }
            }
            None
        };
        let tab_name = |path: &str| path.rsplit('/').next().unwrap_or(path).to_owned();

        self.editor.tabs.update(|tabs| {
            for tab in tabs.iter_mut() {
                if let Some(updated) = move_path(&tab.path) {
                    tab.path = updated.clone();
                    tab.name = tab_name(&updated);
                }
            }
        });
        self.editor.active_path.update(|active| {
            if let Some(current) = active {
                if let Some(updated) = move_path(current) {
                    *current = updated;
                }
            }
        });
        self.diagnostics.update(|map| {
            let moved: Vec<(String, Vec<Diagnostic>)> = map
                .iter()
                .filter_map(|(path, diagnostics)| {
                    move_path(path).map(|updated| (updated, diagnostics.clone()))
                })
                .collect();
            if moved.is_empty() {
                return;
            }
            map.retain(|path, _| move_path(path).is_none());
            for (path, diagnostics) in moved {
                map.insert(path, diagnostics);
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

    /// Whether the active tab is an editable file that can be searched.
    pub fn can_find_in_editor(self) -> bool {
        self.editor.active_tab.with_untracked(|tab| {
            tab.as_ref().is_some_and(|tab| {
                tab.asset_kind.is_none() && !tab.loading && tab.error.is_none() && !tab.preview
            })
        })
    }

    /// Open the editor find widget, optionally with the replace box expanded.
    pub fn open_find(self, replace: bool) {
        if !self.can_find_in_editor() {
            return;
        }
        let find = self.editor.find;
        // Seed the query with the selected text, like vs code.
        if let Some(selected) = self.selected_editor_text() {
            if !selected.is_empty() && !selected.contains('\n') {
                find.query.set(selected);
            }
        }
        find.replace.set(replace);
        find.open.set(true);
        find.index.set(0);
        find.focus_seq.update(|seq| *seq = seq.wrapping_add(1));
    }

    pub fn close_find(self) {
        self.editor.find.open.set(false);
        self.editor.find.replace.set(false);
    }

    /// Move the focused match forward or backward, wrapping around.
    pub fn find_step(self, forward: bool) {
        let matches = self.current_find_matches();
        if matches.is_empty() {
            return;
        }
        let len = matches.len();
        let index = self.editor.find.index.get_untracked() % len;
        let next = if forward {
            (index + 1) % len
        } else {
            (index + len - 1) % len
        };
        self.editor.find.index.set(next);
        self.editor
            .find
            .reveal
            .update(|seq| *seq = seq.wrapping_add(1));
    }

    /// Replace the focused match and keep the next one in focus.
    pub fn replace_current(self) {
        let matches = self.current_find_matches();
        if matches.is_empty() {
            return;
        }
        let len = matches.len();
        let index = self.editor.find.index.get_untracked() % len;
        let replacement = self.editor.find.replacement.get_untracked();
        let Some(content) = self.active_editor_content() else {
            return;
        };
        let updated = replace_ranges(&content, &[matches[index]], &replacement);
        self.set_editor_content(updated);
        self.editor.find.index.set(index);
        self.editor
            .find
            .reveal
            .update(|seq| *seq = seq.wrapping_add(1));
    }

    /// Replace every match in the active tab.
    pub fn replace_all(self) {
        let matches = self.current_find_matches();
        if matches.is_empty() {
            return;
        }
        let replacement = self.editor.find.replacement.get_untracked();
        let Some(content) = self.active_editor_content() else {
            return;
        };
        let updated = replace_ranges(&content, &matches, &replacement);
        self.set_editor_content(updated);
        self.editor.find.index.set(0);
        self.editor
            .find
            .reveal
            .update(|seq| *seq = seq.wrapping_add(1));
    }

    fn active_editor_content(self) -> Option<String> {
        self.editor
            .active_tab
            .with_untracked(|tab| tab.as_ref().map(|tab| tab.content.clone()))
    }

    fn current_find_matches(self) -> Vec<(usize, usize)> {
        let find = self.editor.find;
        let query = find.query.get_untracked();
        let match_case = smart_case(&query);
        self.active_editor_content()
            .map(|content| find_matches(&content, &query, match_case))
            .unwrap_or_default()
    }

    /// Text selected in the editor textarea, if it currently has focus.
    fn selected_editor_text(self) -> Option<String> {
        let document = web_sys::window()?.document()?;
        let area = document
            .active_element()?
            .dyn_into::<web_sys::HtmlTextAreaElement>()
            .ok()?;
        if !area.class_list().contains("editor-textarea") {
            return None;
        }
        let start = area.selection_start().ok().flatten()?;
        let end = area.selection_end().ok().flatten()?;
        if end <= start {
            return None;
        }
        let content = self.active_editor_content()?;
        let start = utf16_to_byte(&content, start);
        let end = utf16_to_byte(&content, end);
        content.get(start..end).map(str::to_owned)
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

    pub fn show_search(self) {
        self.sidebar_view.set(SidebarView::Search);
        self.sidebar_visible.set(true);
        self.search
            .focus_seq
            .update(|seq| *seq = seq.wrapping_add(1));
    }

    pub fn show_explorer(self) {
        self.sidebar_view.set(SidebarView::Explorer);
    }

    /// Run the project-wide search for the current query.
    pub fn run_search(self) {
        let query = self.search.query.get_untracked();
        let seq = self.search.seq.get_untracked().wrapping_add(1);
        self.search.seq.set(seq);
        if query.is_empty() {
            self.search.results.set(None);
            self.search.searching.set(false);
            self.search.error.set(None);
            return;
        }
        if self.folder.get_untracked().is_none() {
            return;
        }
        let match_case = smart_case(&query);
        self.search.searching.set(true);
        spawn_local(async move {
            match tauri_api::search_files(&query, match_case).await {
                Ok(result) => {
                    if self.search.seq.get_untracked() != seq {
                        return;
                    }
                    self.search.searching.set(false);
                    self.search.results.set(Some(result));
                    self.search.error.set(None);
                }
                Err(error) => {
                    if self.search.seq.get_untracked() != seq {
                        return;
                    }
                    self.search.searching.set(false);
                    self.search.error.set(Some(error.message));
                }
            }
        });
    }

    /// Open a file from the search results and select the clicked match.
    pub fn reveal_search_match(self, path: String, start: usize, end: usize) {
        self.pending_reveal.set(Some(PendingReveal {
            path: path.clone(),
            start,
            end,
        }));
        self.open_file(path);
    }

    /// Replace every search match in the folder on disk.
    pub fn replace_in_files(self) {
        let query = self.search.query.get_untracked();
        if query.is_empty() {
            return;
        }
        let Some(results) = self.search.results.get_untracked() else {
            return;
        };
        if results.total_matches == 0 {
            return;
        }
        if !confirm(&format!(
            "Replace {} matches in {} files on disk?",
            results.total_matches,
            results.files.len()
        )) {
            return;
        }
        let replacement = self.search.replace.get_untracked();
        let match_case = smart_case(&query);
        spawn_local(async move {
            match tauri_api::replace_files(&query, &replacement, match_case).await {
                Ok(result) => {
                    self.show_toast(
                        ToastKind::Success,
                        format!(
                            "Replaced {} matches in {} files",
                            result.replacements, result.files_changed
                        ),
                    );
                    self.reload_changed_tabs(result.changed_paths);
                    self.run_search();
                }
                Err(error) => self.show_toast(ToastKind::Error, error.message),
            }
        });
    }

    /// Re-read clean tabs whose files were rewritten on disk.
    fn reload_changed_tabs(self, paths: Vec<String>) {
        for path in paths {
            let reloadable = self.editor.tabs.with_untracked(|tabs| {
                tabs.iter().find(|tab| tab.path == path).map(|tab| {
                    !tab.dirty
                        && !tab.loading
                        && !tab.saving
                        && tab.asset_kind.is_none()
                        && tab.error.is_none()
                })
            });
            if reloadable != Some(true) {
                continue;
            }
            spawn_local(async move {
                let Ok(file) = tauri_api::read_file(&path).await else {
                    return;
                };
                let mut applied = false;
                self.editor.tabs.update(|tabs| {
                    if let Some(tab) = tabs.iter_mut().find(|tab| tab.path == file.path) {
                        // Keep edits typed while the read was in flight.
                        if tab.dirty {
                            return;
                        }
                        tab.content = file.content.clone();
                        tab.original = file.content.clone();
                        tab.size = file.size;
                        tab.dirty = false;
                        tab.error = None;
                        tab.loading = false;
                        applied = true;
                    }
                });
                if applied {
                    let diagnostics = analyze_file(&file.path, &file.content);
                    self.set_diagnostics(file.path, diagnostics);
                }
            });
        }
    }

    pub fn toggle_terminal_maximized(self) {
        self.terminal_maximized
            .update(|maximized| *maximized = !*maximized);
    }

    pub fn show_terminal_panel(self, layout: LayoutState) {
        if !layout.visible(RegionId::BottomPanel) {
            layout.set_region_visible(RegionId::BottomPanel, true);
            bridge::schedule_terminal_fit();
        }
    }

    pub fn hide_terminal_panel(self, layout: LayoutState) {
        self.terminal_maximized.set(false);
        if self.alternate_screen.get_untracked() {
            self.editor_revealed.set(true);
        }
        layout.set_region_visible(RegionId::BottomPanel, false);
    }

    pub fn toggle_terminal_panel(self, layout: LayoutState) {
        if layout.visible(RegionId::BottomPanel) {
            self.hide_terminal_panel(layout);
        } else {
            self.show_terminal_panel(layout);
        }
    }

    pub fn focus_terminal_shortcut(self) {
        if self.folder.get_untracked().is_some() {
            let key = self.active_terminal.get_untracked();
            if let Some(window) = web_sys::window() {
                let callback = Closure::once_into_js(move || {
                    bridge::focus_terminal(key);
                });
                let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                    callback.unchecked_ref(),
                    0,
                );
            } else {
                bridge::focus_terminal(key);
            }
        }
    }

    pub fn clear_terminal_shortcut(self) {
        if self.alternate_screen.get_untracked() {
            return;
        }
        bridge::clear_terminal(self.active_terminal.get_untracked());
    }
}

fn confirm(message: &str) -> bool {
    web_sys::window()
        .and_then(|window| window.confirm_with_message(message).ok())
        .unwrap_or(true)
}

/// Case-sensitive search only when the query contains an uppercase letter.
pub fn smart_case(query: &str) -> bool {
    query.chars().any(char::is_uppercase)
}

/// Byte ranges of every occurrence of `query` in `content`, left to right.
pub fn find_matches(content: &str, query: &str, match_case: bool) -> Vec<(usize, usize)> {
    if query.is_empty() {
        return Vec::new();
    }
    if match_case {
        return content
            .match_indices(query)
            .map(|(start, found)| (start, start + found.len()))
            .collect();
    }
    let query_chars: Vec<char> = query.chars().collect();
    let chars: Vec<(usize, char)> = content.char_indices().collect();
    let mut matches = Vec::new();
    let mut index = 0;
    while index + query_chars.len() <= chars.len() {
        let is_match = query_chars
            .iter()
            .zip(&chars[index..index + query_chars.len()])
            .all(|(query, (_, found))| chars_eq_ignore_case(*query, *found));
        if is_match {
            let start = chars[index].0;
            let end = chars
                .get(index + query_chars.len())
                .map(|(offset, _)| *offset)
                .unwrap_or(content.len());
            matches.push((start, end));
            index += query_chars.len();
        } else {
            index += 1;
        }
    }
    matches
}

fn chars_eq_ignore_case(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

/// UTF-16 code unit offset for a byte offset into `content`.
pub fn utf16_offset(content: &str, byte_offset: usize) -> u32 {
    let slice = content.get(..byte_offset).unwrap_or(content);
    u32::try_from(slice.encode_utf16().count()).unwrap_or(u32::MAX)
}

/// Byte offset for a UTF-16 code unit offset into `content`.
pub fn utf16_to_byte(content: &str, offset: u32) -> usize {
    let mut units = 0_u32;
    for (byte, character) in content.char_indices() {
        if units >= offset {
            return byte;
        }
        units += character.len_utf16() as u32;
    }
    content.len()
}

/// Splice `replacement` over each byte range, right to left so offsets stay valid.
pub fn replace_ranges(content: &str, ranges: &[(usize, usize)], replacement: &str) -> String {
    let mut updated = content.to_owned();
    for &(start, end) in ranges.iter().rev() {
        if start <= end && end <= updated.len() {
            updated.replace_range(start..end, replacement);
        }
    }
    updated
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_matches_is_case_sensitive_on_request() {
        let content = "let Foo = foo;";
        assert_eq!(
            find_matches(content, "foo", true),
            vec![(10, 13)],
            "only the lowercase foo matches"
        );
        assert_eq!(find_matches(content, "foo", false), vec![(4, 7), (10, 13)]);
    }

    #[test]
    fn find_matches_handles_unicode_and_empty_queries() {
        assert!(find_matches("hello", "", false).is_empty());
        let content = "héllo héllo";
        let matches = find_matches(content, "HÉ", false);
        assert_eq!(matches.len(), 2);
        assert_eq!(&content[matches[0].0..matches[0].1], "hé");
    }

    #[test]
    fn utf16_offsets_round_trip_surrogates() {
        let content = "a😀b\nc";
        // 😀 is two UTF-16 units and four utf-8 bytes.
        assert_eq!(utf16_offset(content, 0), 0);
        assert_eq!(utf16_offset(content, 1), 1);
        assert_eq!(utf16_offset(content, 5), 3);
        assert_eq!(utf16_to_byte(content, 0), 0);
        assert_eq!(utf16_to_byte(content, 3), 5);
        assert_eq!(utf16_to_byte(content, 99), content.len());
    }

    #[test]
    fn replace_ranges_keeps_offsets_valid() {
        let content = "one two one two";
        let matches = find_matches(content, "one", true);
        assert_eq!(replace_ranges(content, &matches, "1"), "1 two 1 two");
        assert_eq!(replace_ranges(content, &matches[..1], ""), " two one two");
        assert_eq!(replace_ranges(content, &[], "x"), content);
    }
}
