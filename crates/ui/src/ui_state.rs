use leptos::prelude::*;

/// Transient picker visibility shared by the shell, dashboard and commands.
/// Keeping it separate avoids mixing overlay state into files or persisted layouts.
#[derive(Clone, Copy)]
pub struct WorkbenchUiState {
    pub file_finder_open: RwSignal<bool>,
    pub cheatsheet_open: RwSignal<bool>,
    pub terminal_picker_open: RwSignal<bool>,
}

impl WorkbenchUiState {
    pub fn new() -> Self {
        Self {
            file_finder_open: RwSignal::new(false),
            cheatsheet_open: RwSignal::new(false),
            terminal_picker_open: RwSignal::new(false),
        }
    }

    pub fn close_all(self) {
        self.file_finder_open.set(false);
        self.cheatsheet_open.set(false);
        self.terminal_picker_open.set(false);
    }

    pub fn any_open(self) -> bool {
        self.file_finder_open.get_untracked()
            || self.cheatsheet_open.get_untracked()
            || self.terminal_picker_open.get_untracked()
    }
}

impl Default for WorkbenchUiState {
    fn default() -> Self {
        Self::new()
    }
}
