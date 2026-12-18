use leptos::prelude::*;

use crate::layout::{LayoutState, RegionId, SettingsTab};
use crate::store::{AppStore, NewEntryKind};
use crate::tree_state::{Row, RowKind, TreeStore, TREE_INDENT_PX};

use super::icons::{ChevronDown, ChevronRight, CloseIcon, FileIcon, FolderIcon, FolderOpenIcon};
use super::region_header::RegionHeader;

#[component]
pub fn FileTree() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let layout = expect_context::<LayoutState>();
    let tree = store.tree;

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
                    <button
                        class="icon-btn small"
                        on:click=move |_| layout.open_settings(SettingsTab::Appearance)
                        title="Preferences (⌘,)"
                        aria-label="open preferences"
                    >
                        <img class="flaticon" src="/flaticon-preferences.png" alt="" />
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
                                        .map(|row| render_row(tree, store, row))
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

fn render_row(tree: TreeStore, store: AppStore, row: Row) -> AnyView {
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
            let click_path = path.clone();
            let active_path = path.clone();
            let title = path.clone();
            let icon_name = name.clone();
            let class = if is_dir {
                "tree-row dir"
            } else {
                "tree-row file"
            };
            view! {
                <button
                    class=class
                    class:active=move || {
                        !is_dir
                            && store.editor.active_path.get().as_deref() == Some(active_path.as_str())
                    }
                    style=format!("padding-left: {padding}")
                    title=title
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
                    <span class="tree-name">{name}</span>
                    {is_symlink.then(|| view! { <span class="tree-badge" title="symlink">"@"</span> })}
                    {(is_dir && loading).then(|| view! { <span class="tree-badge">"…"</span> })}
                </button>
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
