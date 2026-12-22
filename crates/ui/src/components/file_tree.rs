use std::collections::{BTreeMap, HashMap};

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::diagnostics::{Diagnostic, DiagnosticSeverity};
use crate::layout::{LayoutState, RegionId};
use crate::store::{AppStore, NewEntryKind};
use crate::tauri_api::GitFileStatus;
use crate::tree_state::{Row, RowKind, TreeStore, TREE_INDENT_PX};

use super::icons::{ChevronDown, ChevronRight, CloseIcon, FileIcon, FolderIcon, FolderOpenIcon};
use super::region_header::RegionHeader;

#[component]
pub fn FileTree() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let layout = expect_context::<LayoutState>();
    let tree = store.tree;
    let hovered = RwSignal::new(None::<(String, String)>);

    // Enter while a file row is hovered starts an inline rename, like the
    // explorer in vscode. Rows also handle Enter when they have focus.
    let key_listener = window_event_listener(leptos::ev::keydown, move |event| {
        if event.key() != "Enter" || event.meta_key() || event.ctrl_key() || event.alt_key() {
            return;
        }
        if store.rename.path.with_untracked(Option::is_some)
            || store.new_entry_kind.with_untracked(Option::is_some)
        {
            return;
        }
        if layout.settings_open.get_untracked()
            || layout.palette_open.get_untracked()
            || layout.theme_picker_open.get_untracked()
        {
            return;
        }
        let Some((path, name)) = hovered.get_untracked() else {
            return;
        };
        let typing = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|element| {
                element
                    .closest("input, textarea, select, button, a, [contenteditable='true']")
                    .ok()
                    .flatten()
                    .is_some()
            });
        if typing {
            return;
        }
        event.prevent_default();
        store.start_rename(path, name);
    });
    on_cleanup(move || key_listener.remove());

    view! {
        <aside
            class="sidebar"
            style=move || format!("width: {}px", layout.sidebar_width())
        >
            <div class="sidebar-header">
                <RegionHeader region=RegionId::Explorer label="Explorer" class="sidebar-title" />
                <div class="sidebar-actions">
                    <button
                        class="icon-btn small"
                        disabled=move || store.folder.with(|folder| folder.is_none())
                        on:click=move |_| store.start_new_entry(NewEntryKind::File)
                        title="New File"
                        aria-label="new file"
                    >
                        <img class="flaticon" src="/flaticon-new-file.png" alt="" />
                    </button>
                    <button
                        class="icon-btn small"
                        disabled=move || store.folder.with(|folder| folder.is_none())
                        on:click=move |_| store.start_new_entry(NewEntryKind::Folder)
                        title="New Folder"
                        aria-label="new folder"
                    >
                        <img class="flaticon" src="/flaticon-new-folder.png" alt="" />
                    </button>
                    <button
                        class="icon-btn small"
                        class:active=move || tree.show_hidden.get()
                        on:click=move |_| tree.toggle_hidden()
                        title="Toggle Hidden Files"
                        aria-label="toggle hidden files"
                    >
                        <img
                            class="flaticon"
                            src=move || {
                                if tree.show_hidden.get() {
                                    "/flaticon-view.png"
                                } else {
                                    "/flaticon-unview.png"
                                }
                            }
                            alt=""
                        />
                    </button>
                    <button
                        class="icon-btn small"
                        disabled=move || store.folder.with(|folder| folder.is_none())
                        on:click=move |_| tree.spawn_load_root()
                        title="Refresh Explorer"
                        aria-label="refresh files"
                    >
                        <img class="flaticon" src="/flaticon-retry.png" alt="" />
                    </button>
                </div>
            </div>
            <div class="sidebar-body">
                {move || {
                    let Some(folder) = store.folder.get() else {
                        return view! {
                            <div class="explorer-empty">
                                <p>"You have not yet opened a folder."</p>
                                <button
                                    class="btn subtle small"
                                    on:click=move |_| store.pick_folder_flow()
                                >
                                    "Open Folder"
                                </button>
                            </div>
                        }
                        .into_any();
                    };
                    let section_name = folder.name.to_uppercase();
                    let root_path = folder.root;
                    view! {
                        <div class="explorer-section">
                            <div class="section-row" title=root_path>
                                <ChevronDown />
                                <span class="section-name">{section_name}</span>
                            </div>
                            {move || {
                                store
                                    .new_entry_kind
                                    .get()
                                    .map(|kind| view! { <NewEntryForm store=store kind=kind /> })
                            }}
                            <div class="tree-scroll" role="tree" aria-label="files">
                                {move || {
                                    if tree.root_loading.get() {
                                        return view! {
                                            <div class="tree-row placeholder" style="padding-left: 24px">
                                                "loading files…"
                                            </div>
                                        }
                                        .into_any();
                                    }
                                    if let Some(error) = tree.root_error.get() {
                                        return view! {
                                            <div class="tree-state error">
                                                <p>{error}</p>
                                                <button
                                                    class="btn subtle small"
                                                    on:click=move |_| tree.spawn_load_root()
                                                >
                                                    <img class="flaticon" src="/flaticon-retry.png" alt="" />
                                                    <span>"Retry"</span>
                                                </button>
                                            </div>
                                        }
                                        .into_any();
                                    }
                                    let rows = tree.rows.get();
                                    if rows.is_empty() {
                                        return view! {
                                            <div class="tree-state">"This folder is empty."</div>
                                        }
                                        .into_any();
                                    }
                                    rows.into_iter()
                                        .map(|row| render_row(tree, store, hovered, row))
                                        .collect_view()
                                        .into_any()
                                }}
                            </div>
                        </div>
                    }
                    .into_any()
                }}
            </div>
        </aside>
    }
}

#[component]
fn NewEntryForm(store: AppStore, kind: NewEntryKind) -> impl IntoView {
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let placeholder = match kind {
        NewEntryKind::File => "New file name",
        NewEntryKind::Folder => "New folder name",
    };
    let icon = match kind {
        NewEntryKind::File => "/flaticon-new-file.png",
        NewEntryKind::Folder => "/flaticon-new-folder.png",
    };

    Effect::new(move |_| {
        if let Some(input) = input_ref.get() {
            let _ = input.focus();
        }
    });

    let on_keydown = move |event: web_sys::KeyboardEvent| match event.key().as_str() {
        "Enter" => {
            event.prevent_default();
            store.submit_new_entry();
        }
        "Escape" => {
            event.prevent_default();
            store.cancel_new_entry();
        }
        _ => {}
    };

    view! {
        <div class="new-entry-form">
            <img class="flaticon" src=icon alt="" />
            <input
                node_ref=input_ref
                type="text"
                prop:value=move || store.new_entry_name.get()
                placeholder=placeholder
                autocomplete="off"
                autocapitalize="off"
                spellcheck="false"
                aria-label=placeholder
                on:input=move |event| store.new_entry_name.set(event_target_value(&event))
                on:keydown=on_keydown
            />
            <button
                class="new-entry-add"
                disabled=move || store.creating_entry.get()
                on:click=move |_| store.submit_new_entry()
                title="Create (Enter)"
            >
                {move || if store.creating_entry.get() { "Adding…" } else { "Add" }}
            </button>
            <button
                class="icon-btn small"
                on:click=move |_| store.cancel_new_entry()
                title="Cancel (Esc)"
                aria-label="cancel"
            >
                <CloseIcon />
            </button>
        </div>
    }
}

fn padding_for(depth: usize) -> String {
    format!("{}px", 4 + depth * TREE_INDENT_PX)
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct GitDecoration {
    badge: Option<String>,
    class: &'static str,
    title: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DiagnosticDecoration {
    badge: String,
    class: &'static str,
    title: String,
}

fn status_label(code: &str) -> &'static str {
    match code {
        "M" => "modified",
        "A" => "added",
        "D" => "deleted",
        "R" => "renamed",
        "C" => "copied",
        "U" => "conflict",
        "T" => "type changed",
        "?" => "untracked",
        _ => "changed",
    }
}

fn git_file_decoration(status: &GitFileStatus) -> Option<GitDecoration> {
    let index = status.index.as_deref().filter(|code| *code != "?");
    let worktree = status.worktree.as_deref();
    let untracked = worktree == Some("?") || status.index.as_deref() == Some("?");
    if untracked {
        return Some(GitDecoration {
            badge: Some("U".into()),
            class: "untracked",
            title: "Untracked".into(),
        });
    }
    if index.is_none() && worktree.is_none() {
        return None;
    }
    let conflicted = index == Some("U")
        || worktree == Some("U")
        || matches!(
            (index, worktree),
            (Some("A"), Some("A")) | (Some("D"), Some("D"))
        );
    let badge = if conflicted {
        "U".to_owned()
    } else {
        match (index, worktree) {
            (Some(staged), Some(unstaged)) if staged == unstaged => staged.to_owned(),
            (Some(staged), Some(unstaged)) => format!("{staged}{unstaged}"),
            (Some(staged), None) => staged.to_owned(),
            (None, Some(unstaged)) => unstaged.to_owned(),
            _ => return None,
        }
    };
    let class = if conflicted {
        "conflict"
    } else if index == Some("D") || worktree == Some("D") {
        "deleted"
    } else if status.staged && !status.unstaged {
        "staged"
    } else if status.staged && status.unstaged {
        if worktree == Some("M") || worktree == Some("T") {
            "modified"
        } else {
            "staged"
        }
    } else {
        "modified"
    };
    let title = if conflicted {
        "Conflict".to_owned()
    } else if status.staged && status.unstaged {
        format!(
            "Staged: {} · Unstaged: {}",
            status_label(index.unwrap_or("")),
            status_label(worktree.unwrap_or(""))
        )
    } else if status.staged {
        format!("Staged: {}", status_label(index.unwrap_or("")))
    } else {
        format!("Unstaged: {}", status_label(worktree.unwrap_or("")))
    };
    Some(GitDecoration {
        badge: Some(badge),
        class,
        title,
    })
}

fn aggregate_git_status(
    files: &BTreeMap<String, GitFileStatus>,
    path: &str,
    is_dir: bool,
) -> Option<GitDecoration> {
    if !is_dir {
        return files.get(path).and_then(git_file_decoration);
    }
    let prefix = format!("{path}/");
    let mut best: Option<(u8, GitDecoration)> = None;
    let mut changed_files = 0_usize;
    for (file_path, status) in files {
        if !file_path.starts_with(&prefix) {
            continue;
        }
        let Some(decoration) = git_file_decoration(status) else {
            continue;
        };
        changed_files += 1;
        let priority = match decoration.class {
            "conflict" | "deleted" => 4,
            "modified" => 3,
            _ => 2,
        };
        if best.as_ref().is_none_or(|(current, _)| priority > *current) {
            best = Some((priority, decoration));
        }
    }
    best.map(|(_, mut decoration)| {
        decoration.badge = None;
        decoration.title = format!(
            "{changed_files} changed {}",
            if changed_files == 1 { "file" } else { "files" }
        );
        decoration
    })
}

fn aggregate_diagnostics(
    diagnostics: &HashMap<String, Vec<Diagnostic>>,
    path: &str,
    is_dir: bool,
) -> Option<DiagnosticDecoration> {
    let prefix = format!("{path}/");
    let mut errors = 0_usize;
    let mut warnings = 0_usize;
    let mut first_message: Option<String> = None;
    let mut consider = |diagnostics: &[Diagnostic]| {
        for diagnostic in diagnostics {
            match diagnostic.severity {
                DiagnosticSeverity::Error => errors += 1,
                DiagnosticSeverity::Warning => warnings += 1,
            }
            if first_message.is_none() {
                first_message = Some(diagnostic.message.clone());
            }
        }
    };
    if is_dir {
        for (file_path, file_diagnostics) in diagnostics {
            if file_path.starts_with(&prefix) {
                consider(file_diagnostics);
            }
        }
    } else if let Some(file_diagnostics) = diagnostics.get(path) {
        consider(file_diagnostics);
    }
    drop(consider);
    if errors == 0 && warnings == 0 {
        return None;
    }
    let (class, badge, title) = if errors > 0 {
        let suffix = if warnings > 0 {
            format!(
                ", {warnings} {}",
                if warnings == 1 { "warning" } else { "warnings" }
            )
        } else {
            String::new()
        };
        (
            "has-error",
            errors.to_string(),
            format!(
                "{errors} {}{suffix}: {}",
                if errors == 1 { "error" } else { "errors" },
                first_message.unwrap_or_default()
            ),
        )
    } else {
        (
            "has-warning",
            warnings.to_string(),
            format!(
                "{warnings} {}: {}",
                if warnings == 1 { "warning" } else { "warnings" },
                first_message.unwrap_or_default()
            ),
        )
    };
    Some(DiagnosticDecoration {
        badge,
        class,
        title,
    })
}

fn render_row(
    tree: TreeStore,
    store: AppStore,
    hovered: RwSignal<Option<(String, String)>>,
    row: Row,
) -> AnyView {
    let Row { depth, kind } = row;
    let padding = padding_for(depth);
    match kind {
        RowKind::Entry {
            path,
            name,
            is_dir,
            is_symlink,
            expanded,
            loading,
        } => {
            let rename_path = path.clone();
            let rename_name = name.clone();
            view! {
                {move || {
                    let renaming = store
                        .rename
                        .path
                        .with(|current| current.as_deref() == Some(rename_path.as_str()));
                    if renaming {
                        view! { <RenameRow store=store depth=depth name=rename_name.clone() /> }
                            .into_any()
                    } else {
                        render_entry_row(
                            tree,
                            store,
                            hovered,
                            depth,
                            path.clone(),
                            name.clone(),
                            is_dir,
                            is_symlink,
                            expanded,
                            loading,
                        )
                    }
                }}
            }
            .into_any()
        }
        RowKind::Message { text } => view! {
            <div class="tree-row placeholder" style=format!("padding-left: {padding}")>
                {text}
            </div>
        }
        .into_any(),
        RowKind::LoadMore { path, loading } => {
            let click_path = path.clone();
            let label = if loading { "Loading…" } else { "Load More" };
            view! {
                <button
                    class="tree-row loadmore"
                    style=format!("padding-left: {padding}")
                    disabled=loading
                    on:click=move |_| tree.load_more(click_path.clone())
                >
                    {label}
                </button>
            }
            .into_any()
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_entry_row(
    tree: TreeStore,
    store: AppStore,
    hovered: RwSignal<Option<(String, String)>>,
    depth: usize,
    path: String,
    name: String,
    is_dir: bool,
    is_symlink: bool,
    expanded: bool,
    loading: bool,
) -> AnyView {
    let padding = padding_for(depth);
    let click_path = path.clone();
    let icon_name = name.clone();
    let row_class_path = path.clone();
    let row_title_path = path.clone();
    let name_class_path = path.clone();
    let diag_badge_path = path.clone();
    let diag_title_path = path.clone();
    let git_badge_path = path.clone();
    let git_class_path = path.clone();
    let git_title_path = path.clone();
    let hover_path = path.clone();
    let hover_name = name.clone();
    let leave_path = path.clone();
    let key_path = path.clone();
    let key_name = name.clone();
    let base_class = if is_dir {
        "tree-row dir"
    } else {
        "tree-row file"
    };
    view! {
        <button
            class=move || {
                let mut classes = vec![base_class.to_owned()];
                if !is_dir
                    && store
                        .editor
                        .active_path
                        .with(|active| active.as_deref() == Some(row_class_path.as_str()))
                {
                    classes.push("active".into());
                }
                if let Some(decoration) = store.git_files.with(|files| {
                    aggregate_git_status(files, &git_class_path, is_dir)
                }) {
                    classes.push(decoration.class.to_owned());
                }
                if let Some(decoration) = store.diagnostics.with(|map| {
                    aggregate_diagnostics(map, &git_class_path, is_dir)
                }) {
                    classes.push(decoration.class.to_owned());
                }
                classes.join(" ")
            }
            style=format!("padding-left: {padding}")
            title=move || {
                let mut parts = vec![row_title_path.clone()];
                if let Some(decoration) = store.diagnostics.with(|map| {
                    aggregate_diagnostics(map, &diag_title_path, is_dir)
                }) {
                    parts.insert(0, decoration.title);
                }
                if let Some(decoration) = store.git_files.with(|files| {
                    aggregate_git_status(files, &git_title_path, is_dir)
                }) {
                    parts.insert(0, decoration.title);
                }
                parts.join(" — ")
            }
            on:mouseenter=move |_| hovered.set(Some((hover_path.clone(), hover_name.clone())))
            on:mouseleave=move |_| {
                let leave_path = leave_path.clone();
                hovered.update(|current| {
                    if current.as_ref().is_some_and(|(path, _)| path == &leave_path) {
                        *current = None;
                    }
                });
            }
            on:keydown=move |event: web_sys::KeyboardEvent| {
                if is_dir {
                    return;
                }
                if event.key() == "Enter" || event.key() == "F2" {
                    event.prevent_default();
                    event.stop_propagation();
                    store.start_rename(key_path.clone(), key_name.clone());
                }
            }
            on:click=move |_| {
                if is_dir {
                    tree.toggle_dir(click_path.clone());
                } else {
                    store.open_file(click_path.clone());
                }
            }
        >
            {if is_dir {
                view! {
                    <span class="tree-chevron">
                        {if expanded {
                            view! { <ChevronDown /> }.into_any()
                        } else {
                            view! { <ChevronRight /> }.into_any()
                        }}
                    </span>
                    <span class="tree-icon">
                        {if expanded {
                            view! { <FolderOpenIcon /> }.into_any()
                        } else {
                            view! { <FolderIcon /> }.into_any()
                        }}
                    </span>
                }
                .into_any()
            } else {
                view! {
                    <span class="tree-chevron"></span>
                    <span class="tree-icon"><FileIcon name=icon_name /></span>
                }
                .into_any()
            }}
            <span
                class=move || {
                    let mut classes = vec!["tree-name".to_owned()];
                    if let Some(decoration) = store.diagnostics.with(|map| {
                        aggregate_diagnostics(map, &name_class_path, is_dir)
                    }) {
                        classes.push(decoration.class.to_owned());
                    }
                    classes.join(" ")
                }
            >
                {name}
            </span>
            <span class="tree-decorations">
                {move || {
                    store
                        .diagnostics
                        .with(|map| aggregate_diagnostics(map, &diag_badge_path, is_dir))
                        .map(|decoration| {
                            view! {
                                <span
                                    class=format!("tree-badge diag-badge {}", decoration.class)
                                    title=decoration.title
                                >
                                    {decoration.badge}
                                </span>
                            }
                        })
                }}
                {move || {
                    let decoration = store
                        .git_files
                        .with(|files| aggregate_git_status(files, &git_badge_path, is_dir))?;
                    let badge = decoration.badge?;
                    Some(view! {
                        <span class="tree-badge git-badge" title=decoration.title>
                            {badge}
                        </span>
                    })
                }}
                {is_symlink.then(|| view! { <span class="tree-badge" title="symlink">"@"</span> })}
                {(is_dir && loading).then(|| view! { <span class="tree-badge">"…"</span> })}
            </span>
        </button>
    }
    .into_any()
}

/// Inline filename editor shown in place of a tree row while renaming.
#[component]
fn RenameRow(store: AppStore, depth: usize, name: String) -> impl IntoView {
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let padding = padding_for(depth);

    Effect::new(move |_| {
        if let Some(input) = input_ref.get() {
            let _ = input.focus();
            // Select the stem, keeping the extension unselected like vscode.
            let value = input.value();
            let end = value
                .rfind('.')
                .filter(|index| *index > 0)
                .unwrap_or(value.len());
            let _ = input.set_selection_range(0, end as u32);
        }
    });

    view! {
        <div class="tree-row file renaming" style=format!("padding-left: {padding}")>
            <span class="tree-chevron"></span>
            <span class="tree-icon"><FileIcon name=name /></span>
            <input
                node_ref=input_ref
                class="tree-rename-input"
                type="text"
                autocomplete="off"
                autocapitalize="off"
                spellcheck="false"
                aria-label="rename file"
                prop:value=move || store.rename.value.get()
                on:input=move |event| store.set_rename_value(event_target_value(&event))
                on:keydown=move |event: web_sys::KeyboardEvent| match event.key().as_str() {
                    "Enter" => {
                        event.prevent_default();
                        event.stop_propagation();
                        store.submit_rename();
                    }
                    "Escape" => {
                        event.prevent_default();
                        event.stop_propagation();
                        store.cancel_rename();
                    }
                    _ => {}
                }
                on:blur=move |_| {
                    if !store.rename.busy.get_untracked()
                        && store.rename.path.get_untracked().is_some()
                    {
                        store.submit_rename();
                    }
                }
            />
            {move || {
                store
                    .rename
                    .busy
                    .get()
                    .then(|| view! { <span class="tree-badge">"…"</span> })
            }}
        </div>
    }
}
