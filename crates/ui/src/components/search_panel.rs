use leptos::prelude::*;

use crate::layout::{LayoutState, RegionId};
use crate::store::AppStore;
use crate::tauri_api::FileMatches;

use super::icons::{ChevronDown, CloseIcon, FileIcon};
use super::region_header::RegionHeader;

#[component]
pub fn SearchPanel() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let layout = expect_context::<LayoutState>();
    let input_ref = NodeRef::<leptos::html::Input>::new();

    // Focus the box when the panel opens or ⌘⇧F is pressed again.
    Effect::new(move |_| {
        let _ = store.search.focus_seq.get();
        if let Some(input) = input_ref.get() {
            let _ = input.focus();
            input.select();
        }
    });

    let clear = move || {
        store.search.query.set(String::new());
        store.run_search();
        if let Some(input) = input_ref.get() {
            input.set_value("");
            let _ = input.focus();
        }
    };

    let root = move || {
        store
            .folder
            .get()
            .map(|folder| folder.root)
            .unwrap_or_default()
    };

    view! {
        <aside class="sidebar" style=move || format!("width: {}px", layout.sidebar_width())>
            <div class="sidebar-header">
                <RegionHeader region=RegionId::Explorer label="Search" class="sidebar-title" />
                <div class="sidebar-actions">
                    <button
                        class="icon-btn small"
                        disabled=move || store.search.query.get().is_empty()
                        on:click=move |_| store.run_search()
                        title="Refresh Search"
                        aria-label="refresh search"
                    >
                        <img class="flaticon" src="/flaticon-retry.png" alt="" />
                    </button>
                </div>
            </div>
            <div class="sidebar-body">
                <div class="search-row">
                    <div class="search-box">
                        <img class="flaticon" src="/flaticon-search.png" alt="" />
                        <input
                            node_ref=input_ref
                            class="search-input"
                            placeholder="Search files"
                            autocomplete="off"
                            autocapitalize="off"
                            spellcheck="false"
                            aria-label="search files"
                            prop:value=move || store.search.query.get()
                            on:input=move |event| {
                                store.search.query.set(event_target_value(&event));
                                store.run_search();
                            }
                            on:keydown=move |event: web_sys::KeyboardEvent| match event.key().as_str() {
                                "Enter" => {
                                    event.prevent_default();
                                    store.run_search();
                                }
                                "Escape" => {
                                    event.prevent_default();
                                    clear();
                                }
                                _ => {}
                            }
                        />
                        {move || {
                            (!store.search.query.get().is_empty())
                                .then(|| {
                                    view! {
                                        <button
                                            class="search-clear"
                                            on:click=move |_| clear()
                                            title="Clear Search"
                                            aria-label="clear search"
                                        >
                                            <CloseIcon />
                                        </button>
                                    }
                                })
                        }}
                    </div>
                </div>
                <div class="search-row">
                    <div class="search-box">
                        <img class="flaticon" src="/flaticon-apply.png" alt="" />
                        <input
                            class="search-input"
                            placeholder="Replace"
                            autocomplete="off"
                            autocapitalize="off"
                            spellcheck="false"
                            aria-label="replace"
                            prop:value=move || store.search.replace.get()
                            on:input=move |event| {
                                store.search.replace.set(event_target_value(&event));
                            }
                            on:keydown=move |event: web_sys::KeyboardEvent| {
                                if event.key() == "Enter" {
                                    event.prevent_default();
                                    store.replace_in_files();
                                }
                            }
                        />
                        <button
                            class="search-replace-all"
                            on:click=move |_| store.replace_in_files()
                            title="Replace All"
                            aria-label="replace all"
                        >
                            "All"
                        </button>
                    </div>
                </div>
                <div class="search-results">{move || render_results(store, &root())}</div>
            </div>
        </aside>
    }
}

fn render_results(store: AppStore, root: &str) -> AnyView {
    if let Some(error) = store.search.error.get() {
        return view! { <div class="search-state error">{error}</div> }.into_any();
    }
    if store.search.searching.get() {
        return view! { <div class="search-state">"Searching…"</div> }.into_any();
    }
    let Some(result) = store.search.results.get() else {
        return view! {
            <div class="search-state muted">"Type to search every file in the folder."</div>
        }
        .into_any();
    };
    if result.files.is_empty() {
        return view! { <div class="search-state muted">"No results."</div> }.into_any();
    }
    let summary = if result.truncated {
        format!(
            "{} results in {} files (truncated)",
            result.total_matches,
            result.files.len()
        )
    } else {
        format!(
            "{} results in {} files",
            result.total_matches,
            result.files.len()
        )
    };
    view! {
        <div class="search-summary">{summary}</div>
        {result
            .files
            .into_iter()
            .map(|file| render_file(store, root, file))
            .collect_view()}
    }
    .into_any()
}

fn render_file(store: AppStore, root: &str, file: FileMatches) -> AnyView {
    let relative = file
        .path
        .strip_prefix(root)
        .unwrap_or(file.path.as_str())
        .trim_start_matches('/')
        .to_owned();
    let name = relative
        .rsplit('/')
        .next()
        .unwrap_or(relative.as_str())
        .to_owned();
    let directory = relative
        .rsplit_once('/')
        .map(|(directory, _)| directory.to_owned())
        .unwrap_or_default();
    let count = file.matches.len();
    let icon_name = name.clone();
    let path_title = file.path.clone();
    let file_path = file.path.clone();
    view! {
        <div class="search-file">
            <div class="search-file-head" title=path_title>
                <ChevronDown />
                <FileIcon name=icon_name />
                <span class="search-file-name">{name}</span>
                <span class="search-file-dir">{directory}</span>
                <span class="search-file-count">{count}</span>
            </div>
            {file
                .matches
                .into_iter()
                .map(|hit| {
                    let path = file_path.clone();
                    let start = hit.start;
                    let end = hit.end;
                    let line = hit.line;
                    let preview = hit.preview;
                    let preview_start = hit.preview_start.min(preview.len());
                    let preview_end = hit.preview_end.clamp(preview_start, preview.len());
                    let before = preview[..preview_start].to_owned();
                    let matched = preview[preview_start..preview_end].to_owned();
                    let after = preview[preview_end..].to_owned();
                    view! {
                        <button
                            class="search-match"
                            title=format!("Line {line}")
                            on:click=move |_| store.reveal_search_match(path.clone(), start, end)
                        >
                            <span class="search-line-num">{line.to_string()}</span>
                            <span class="search-line-text">
                                {before}<mark class="search-hit">{matched}</mark>{after}
                            </span>
                        </button>
                    }
                })
                .collect_view()}
        </div>
    }
    .into_any()
}
