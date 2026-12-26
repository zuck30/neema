//! The single source of truth for keyboard shortcuts shown in the workbench.

/// A logical grouping used by the keyboard cheatsheet.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShortcutCategory {
    Workspace,
    Editor,
    Terminal,
    View,
}

impl ShortcutCategory {
    pub const ALL: [Self; 4] = [Self::Workspace, Self::Editor, Self::Terminal, Self::View];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Workspace => "Workspace",
            Self::Editor => "Editor",
            Self::Terminal => "Terminal",
            Self::View => "View",
        }
    }

    pub const fn slug(self) -> &'static str {
        match self {
            Self::Workspace => "workspace",
            Self::Editor => "editor",
            Self::Terminal => "terminal",
            Self::View => "view",
        }
    }
}

/// A static keyboard binding and its user-facing documentation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Shortcut {
    pub chord: &'static str,
    pub action: &'static str,
    pub note: &'static str,
    pub category: ShortcutCategory,
}

impl Shortcut {
    /// Whether any visible shortcut metadata contains the search query.
    pub fn matches_query(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        query.is_empty()
            || self.chord.to_lowercase().contains(&query)
            || self.action.to_lowercase().contains(&query)
            || self.note.to_lowercase().contains(&query)
            || self.category.label().to_lowercase().contains(&query)
    }
}

/// Every shortcut documented in settings and the keyboard cheatsheet.
pub const SHORTCUTS: &[Shortcut] = &[
    Shortcut {
        chord: "⌘O",
        action: "Open folder",
        note: "",
        category: ShortcutCategory::Workspace,
    },
    Shortcut {
        chord: "⌘⇧O",
        action: "Reopen last folder",
        note: "",
        category: ShortcutCategory::Workspace,
    },
    Shortcut {
        chord: "⌘P",
        action: "Quick open / fuzzy file finder",
        note: "",
        category: ShortcutCategory::Workspace,
    },
    Shortcut {
        chord: "⌘⇧P",
        action: "Open command palette",
        note: "Overrides system print dialog in the workbench.",
        category: ShortcutCategory::Workspace,
    },
    Shortcut {
        chord: "⌘,",
        action: "Open settings",
        note: "",
        category: ShortcutCategory::Workspace,
    },
    Shortcut {
        chord: "⌘/",
        action: "Toggle keyboard cheatsheet",
        note: "",
        category: ShortcutCategory::Workspace,
    },
    Shortcut {
        chord: "Esc",
        action: "Cancel drag, close palette/settings or floating region",
        note: "",
        category: ShortcutCategory::Workspace,
    },
    Shortcut {
        chord: "⌘S",
        action: "Save active editor tab",
        note: "",
        category: ShortcutCategory::Editor,
    },
    Shortcut {
        chord: "⌘⇧V",
        action: "Toggle Markdown preview",
        note: "",
        category: ShortcutCategory::Editor,
    },
    Shortcut {
        chord: "⌘F",
        action: "Find in active editor",
        note: "",
        category: ShortcutCategory::Editor,
    },
    Shortcut {
        chord: "⌘⌥F",
        action: "Replace in active editor",
        note: "",
        category: ShortcutCategory::Editor,
    },
    Shortcut {
        chord: "⌘⇧F",
        action: "Search across project",
        note: "",
        category: ShortcutCategory::Editor,
    },
    Shortcut {
        chord: "⌘K",
        action: "Clear terminal viewport",
        note: "",
        category: ShortcutCategory::Terminal,
    },
    Shortcut {
        chord: "⌘`",
        action: "Focus terminal",
        note: "",
        category: ShortcutCategory::Terminal,
    },
    Shortcut {
        chord: "⌘\\",
        action: "Split terminal",
        note: "",
        category: ShortcutCategory::Terminal,
    },
    Shortcut {
        chord: "⌘B",
        action: "Toggle explorer",
        note: "",
        category: ShortcutCategory::View,
    },
    Shortcut {
        chord: "⌘J",
        action: "Maximize or restore terminal panel",
        note: "Shows the panel first if hidden.",
        category: ShortcutCategory::View,
    },
    Shortcut {
        chord: "⌘⇧J",
        action: "Show or hide terminal panel",
        note: "",
        category: ShortcutCategory::View,
    },
    Shortcut {
        chord: "⌘⇧B",
        action: "Toggle activity bar",
        note: "⌘B remains explorer; separate action.",
        category: ShortcutCategory::View,
    },
    Shortcut {
        chord: "⌘⇧S",
        action: "Toggle status bar",
        note: "Save As is not bound; ⌘S still saves.",
        category: ShortcutCategory::View,
    },
    Shortcut {
        chord: "⌘⇧T",
        action: "Toggle title bar",
        note: "",
        category: ShortcutCategory::View,
    },
    Shortcut {
        chord: "⌘=",
        action: "Zoom in",
        note: "",
        category: ShortcutCategory::View,
    },
    Shortcut {
        chord: "⌘-",
        action: "Zoom out",
        note: "",
        category: ShortcutCategory::View,
    },
    Shortcut {
        chord: "⌘0",
        action: "Reset zoom",
        note: "",
        category: ShortcutCategory::View,
    },
    Shortcut {
        chord: "⌘⇧D",
        action: "Dock active floating region back",
        note: "",
        category: ShortcutCategory::View,
    },
    Shortcut {
        chord: "⌘⇧←/→",
        action: "Move active floating window by 16px",
        note: "Only active when a floating region is selected.",
        category: ShortcutCategory::View,
    },
    Shortcut {
        chord: "⌘⇧↑/↓",
        action: "Resize active floating window by 16px",
        note: "Only active when a floating region is selected.",
        category: ShortcutCategory::View,
    },
];
