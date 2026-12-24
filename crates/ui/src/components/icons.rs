use leptos::prelude::*;

use crate::file_icons::svg_for_file;

/// Small monochrome stroke icons that inherit `currentColor`.
#[component]
pub fn ChevronRight() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <path d="M6 3.5 10.5 8 6 12.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
    }
}

#[component]
pub fn ChevronDown() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <path d="M3.5 6 8 10.5 12.5 6" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
    }
}

#[component]
pub fn ChevronUp() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <path d="M3.5 10 8 5.5 12.5 10" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
    }
}

#[component]
pub fn CloseIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <path d="M4 4l8 8M12 4l-8 8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />
        </svg>
    }
}

/// Hide a panel with a downward chevron inside its frame.
#[component]
pub fn HidePanelIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <rect x="2" y="2.5" width="12" height="11" rx="1.5" stroke="currentColor" stroke-width="1.3" />
            <path d="M5.5 8.2 8 10.7l2.5-2.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
    }
}

/// Two side-by-side panes, for splitting the terminal.
#[component]
pub fn SplitTerminalIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <rect x="1.75" y="2.75" width="12.5" height="10.5" rx="1.5" stroke="currentColor" stroke-width="1.3" />
            <path d="M8 3v10" stroke="currentColor" stroke-width="1.3" />
        </svg>
    }
}

/// macOS-style blue gradient folder.
#[component]
pub fn FolderIcon() -> impl IntoView {
    view! {
        <svg class="icon folder-glyph" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <defs>
                <linearGradient id="mac-folder-back" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0" stop-color="#8ad2ff" />
                    <stop offset="1" stop-color="#4a9fe8" />
                </linearGradient>
                <linearGradient id="mac-folder-front" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0" stop-color="#5cb6f5" />
                    <stop offset="1" stop-color="#2c7bd2" />
                </linearGradient>
            </defs>
            <path
                d="M1.3 4.1c0-.55.45-1 1-1h3.2c.28 0 .55.12.74.33L7.3 4.8h6.4c.55 0 1 .45 1 1v1.3H1.3z"
                fill="url(#mac-folder-back)"
            />
            <path
                d="M1.3 6.1h13.4v6.5c0 .55-.45 1-1 1H2.3c-.55 0-1-.45-1-1z"
                fill="url(#mac-folder-front)"
            />
            <path d="M2.2 6.7h11.6" stroke="#c8ebff" stroke-opacity=".5" stroke-width=".7" stroke-linecap="round" />
            <path d="M1.7 7.4h12.6" stroke="#145ca6" stroke-opacity=".22" stroke-width=".5" />
        </svg>
    }
}

/// Slightly opened macOS-style blue folder for expanded tree rows.
#[component]
pub fn FolderOpenIcon() -> impl IntoView {
    view! {
        <svg class="icon folder-glyph" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <defs>
                <linearGradient id="mac-folder-open-back" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0" stop-color="#90d4ff" />
                    <stop offset="1" stop-color="#4b9fe8" />
                </linearGradient>
                <linearGradient id="mac-folder-open-front" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0" stop-color="#74c2f8" />
                    <stop offset="1" stop-color="#3487dc" />
                </linearGradient>
            </defs>
            <path
                d="M1.3 4.1c0-.55.45-1 1-1h3.2c.28 0 .55.12.74.33L7.3 4.8h6.4c.55 0 1 .45 1 1v1H1.3z"
                fill="url(#mac-folder-open-back)"
            />
            <path d="M2.8 5.1h9.7c.35 0 .62.3.58.65l-.1.75H3.2z" fill="#e6f4ff" opacity=".92" />
            <path
                d="M1.3 6.2h13.4v6.4c0 .55-.45 1-1 1H2.3c-.55 0-1-.45-1-1z"
                fill="url(#mac-folder-open-front)"
                opacity=".72"
            />
            <path
                d="M2.1 6.3h11.8c.45 0 .8.39.74.83l-.72 4.86c-.05.34-.34.6-.69.6H2.7c-.35 0-.64-.26-.69-.6l-.65-4.86c-.06-.44.29-.83.74-.83z"
                fill="url(#mac-folder-open-front)"
            />
            <path d="M2.4 6.9h11.2" stroke="#d6f0ff" stroke-opacity=".55" stroke-width=".65" stroke-linecap="round" />
        </svg>
    }
}

/// macOS-style folder with a plus badge for the open-folder action.
#[component]
pub fn OpenFolderIcon() -> impl IntoView {
    view! {
        <svg class="icon folder-glyph" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <defs>
                <linearGradient id="mac-folder-action-back" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0" stop-color="#8ad2ff" />
                    <stop offset="1" stop-color="#4a9fe8" />
                </linearGradient>
                <linearGradient id="mac-folder-action-front" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0" stop-color="#5cb6f5" />
                    <stop offset="1" stop-color="#2c7bd2" />
                </linearGradient>
            </defs>
            <path
                d="M1.2 3.9c0-.55.45-1 1-1h3.1c.28 0 .55.12.74.33l1.06 1.37h6.3c.55 0 1 .45 1 1v6.4c0 .55-.45 1-1 1H2.2c-.55 0-1-.45-1-1z"
                fill="url(#mac-folder-action-back)"
            />
            <path
                d="M1.2 5.9h12.2v6.1c0 .55-.45 1-1 1H2.2c-.55 0-1-.45-1-1z"
                fill="url(#mac-folder-action-front)"
            />
            <circle cx="12.2" cy="11.7" r="3.3" fill="#000000" fill-opacity=".82" />
            <path d="M12.2 9.9v3.6M10.4 11.7h3.6" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" />
        </svg>
    }
}

/// VS Code style language icon for a file name.
#[component]
pub fn FileIcon(name: String) -> impl IntoView {
    let svg = svg_for_file(&name);
    view! { <span class="file-icon" inner_html=svg></span> }
}

#[component]
pub fn HistoryIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <path d="M2.6 8a5.4 5.4 0 1 0 1.6-3.8L2.6 5.8" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" />
            <path d="M2.4 2.8v3h3" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" />
            <path d="M8 5.2V8l2 1.3" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
    }
}

#[component]
pub fn SaveIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <path d="M2.8 2.8h8.1l2.3 2.3v8.1H2.8z" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" />
            <path d="M5.2 2.8v3.4h5.2V2.8M5.1 13.2V9.4h5.8v3.8" stroke="currentColor" stroke-width="1.25" stroke-linejoin="round" />
        </svg>
    }
}

#[component]
pub fn ErrorIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <circle cx="8" cy="8" r="5.4" stroke="currentColor" stroke-width="1.3" />
            <path d="M8 5.1v3.3M8 10.6v.2" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" />
        </svg>
    }
}
