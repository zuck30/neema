/// Maximum commands remembered for one window session.
pub const HISTORY_LIMIT: usize = 200;

/// In-memory command history for the composer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandHistory {
    entries: Vec<String>,
    index: Option<usize>,
    draft: String,
}

impl CommandHistory {
    pub fn push(&mut self, command: &str) {
        if command.trim().is_empty() {
            self.reset_navigation();
            return;
        }
        if self.entries.last().map(String::as_str) != Some(command) {
            self.entries.push(command.to_owned());
            if self.entries.len() > HISTORY_LIMIT {
                let overflow = self.entries.len() - HISTORY_LIMIT;
                self.entries.drain(0..overflow);
            }
        }
        self.reset_navigation();
    }

    pub fn reset_navigation(&mut self) {
        self.index = None;
        self.draft.clear();
    }

    /// Move backward through history, saving the in-progress draft at the newest edge.
    pub fn previous(&mut self, current_input: &str) -> Option<String> {
        if self.entries.is_empty() {
            return None;
        }
        let next_index = match self.index {
            None => {
                self.draft = current_input.to_owned();
                self.entries.len() - 1
            }
            Some(0) => 0,
            Some(index) => index - 1,
        };
        self.index = Some(next_index);
        self.entries.get(next_index).cloned()
    }

    /// Move forward through history and restore the draft when leaving the list.
    pub fn forward(&mut self) -> Option<String> {
        let index = self.index?;
        if index + 1 >= self.entries.len() {
            self.index = None;
            return Some(std::mem::take(&mut self.draft));
        }
        let next_index = index + 1;
        self.index = Some(next_index);
        self.entries.get(next_index).cloned()
    }

    /// Newest commands first for the composer history popover.
    pub fn recent_for_menu(&self, limit: usize) -> Vec<String> {
        self.entries.iter().rev().take(limit).cloned().collect()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_blank_and_consecutive_duplicate_commands() {
        let mut history = CommandHistory::default();
        history.push("  ");
        history.push("ls");
        history.push("ls");
        history.push("cargo test");
        assert_eq!(history.recent_for_menu(10), vec!["cargo test", "ls"]);
    }

    #[test]
    fn navigates_back_and_forth_restoring_draft() {
        let mut history = CommandHistory::default();
        history.push("first");
        history.push("second");
        assert_eq!(history.previous("half typed"), Some("second".into()));
        assert_eq!(history.previous("half typed"), Some("first".into()));
        assert_eq!(history.previous("half typed"), Some("first".into()));
        assert_eq!(history.forward(), Some("second".into()));
        assert_eq!(history.forward(), Some("half typed".into()));
        assert_eq!(history.forward(), None);
    }

    #[test]
    fn caps_history_at_limit() {
        let mut history = CommandHistory::default();
        for index in 0..(HISTORY_LIMIT + 25) {
            history.push(&format!("cmd-{index}"));
        }
        let menu = history.recent_for_menu(1000);
        assert_eq!(menu.len(), HISTORY_LIMIT);
        assert_eq!(menu[0], format!("cmd-{}", HISTORY_LIMIT + 24));
    }
}
