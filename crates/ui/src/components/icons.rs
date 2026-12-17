use leptos::prelude::*;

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
pub fn CloseIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <path d="M4 4l8 8M12 4l-8 8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />
        </svg>
    }
}

#[component]
pub fn ExplorerIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="24" height="24" viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <path d="M7.5 3.5h5.2l3.8 3.8v12.2h-9z" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round" />
            <path d="M12.7 3.5v3.8h3.8" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round" />
            <path d="M9.4 11.2h5.4M9.4 14.2h5.4" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" />
        </svg>
    }
}

#[component]
pub fn TerminalIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="24" height="24" viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <rect x="3.5" y="4.5" width="17" height="15" rx="2" stroke="currentColor" stroke-width="1.4" />
            <path d="m7.2 9 2.6 2.5-2.6 2.5M12.2 14.2h3.6" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
    }
}

#[component]
pub fn FolderIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <path d="M1.8 4.6c0-.6.5-1.1 1.1-1.1h3.2l1.3 1.5h6.7c.6 0 1.1.5 1.1 1.1v5.9c0 .6-.5 1.1-1.1 1.1H2.9c-.6 0-1.1-.5-1.1-1.1z" fill="#dcb67a" />
        </svg>
    }
}

#[component]
pub fn OpenFolderIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <path d="M1.8 4.2c0-.6.5-1.1 1.1-1.1h3.2l1.3 1.5h6.2c.6 0 1.1.5 1.1 1.1v1H1.8z" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round" />
            <path d="M1.8 6.2h12.4l-1.5 6.3H2.1z" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round" />
            <path d="M7 9h3M8.5 7.5v3" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" />
        </svg>
    }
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
pub fn RunIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <path d="M12.5 4v4.3a2 2 0 0 1-2 2H4.6" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" />
            <path d="M7 8.2 4.4 10.4 7 12.6" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
    }
}

#[component]
pub fn RefreshIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <path d="M12.8 8a4.8 4.8 0 1 1-1.4-3.4" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" />
            <path d="M11.8 2.8v2.9H8.9" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
    }
}

#[component]
pub fn EyeIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <path d="M1.6 8s2.4-4.1 6.4-4.1S14.4 8 14.4 8s-2.4 4.1-6.4 4.1S1.6 8 1.6 8z" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" />
            <circle cx="8" cy="8" r="1.9" stroke="currentColor" stroke-width="1.3" />
        </svg>
    }
}

#[component]
pub fn EyeOffIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <path d="M2.2 2.2 13.8 13.8" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" />
            <path d="M6.4 4.1A6.9 6.9 0 0 1 8 3.9c4 0 6.4 4.1 6.4 4.1a11 11 0 0 1-2 2.5M9.9 11.5c-.6.3-1.2.5-1.9.5-4 0-6.4-4-6.4-4a11.5 11.5 0 0 1 2.5-2.9" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
    }
}

#[component]
pub fn ClearIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <path d="M2.8 4.4h10.4M6.2 4.4V2.9h3.6v1.5M4.4 4.4l.6 8.6h6l.6-8.6M6.8 6.8v3.8M9.2 6.8v3.8" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
    }
}

#[component]
pub fn MaximizePanelIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <path d="M3.5 9.5 8 5l4.5 4.5" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
    }
}

#[component]
pub fn RestorePanelIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <path d="M3.5 6.5 8 11l4.5-4.5" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" />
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
pub fn GitBranchIcon() -> impl IntoView {
    view! {
        <svg class="icon" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <circle cx="4.4" cy="3.6" r="1.5" stroke="currentColor" stroke-width="1.2" />
            <circle cx="4.4" cy="12.4" r="1.5" stroke="currentColor" stroke-width="1.2" />
            <circle cx="11.6" cy="6.2" r="1.5" stroke="currentColor" stroke-width="1.2" />
            <path d="M4.4 5.1v5.8M11.6 7.7c0 2.2-2.1 3.2-5.2 3.6" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" />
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

/// Colored monogram badge for common file types, mirroring a code editor's file icon theme.
pub fn file_badge(name: &str) -> AnyView {
    let lower = name.to_ascii_lowercase();
    let extension = lower.rsplit_once('.').map(|(_, ext)| ext).unwrap_or("");
    let (label, class) = match extension {
        "rs" => ("R", "badge-rust"),
        "ts" | "tsx" | "mts" | "cts" => ("TS", "badge-ts"),
        "js" | "jsx" | "mjs" | "cjs" => ("JS", "badge-js"),
        "json" | "jsonc" => ("{}", "badge-json"),
        "md" | "mdx" | "markdown" => ("M", "badge-md"),
        "css" | "scss" | "less" => ("#", "badge-css"),
        "html" | "htm" | "xml" | "svg" => ("<>", "badge-html"),
        "py" | "pyi" => ("PY", "badge-py"),
        "sh" | "bash" | "zsh" | "fish" => (">_", "badge-sh"),
        "toml" => ("T", "badge-toml"),
        "yml" | "yaml" => ("Y", "badge-yaml"),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "ico" => ("IMG", "badge-image"),
        "lock" => ("*", "badge-lock"),
        _ => ("·", "badge-plain"),
    };
    view! { <span class=format!("file-badge {class}") aria-hidden="true">{label}</span> }.into_any()
}
