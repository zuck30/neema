use leptos::prelude::*;

use crate::store::AppStore;
use crate::tree_state::{Row, RowKind, TreeStore, TREE_INDENT_PX};

use super::icons::{file_badge, ChevronDown, ChevronRight, EyeIcon, EyeOffIcon, RefreshIcon};

#[component]
pub fn FileTree() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let tree = store.tree;

    view! {
        <aside class="sidebar">
            <div class="sidebar-header">
                <span class="sidebar-title">"Explorer"</span>
                <div class="sidebar-actions">
                    <button
                        class="icon-btn small"
                        class:active=move || tree.show_hidden.get()
                        on:click=move |_| tree.toggle_hidden()
                        title="Show Hidden Files"
                        aria-label="toggle hidden files"
                    >
                        {move || {
                            if tree.show_hidden.get() {
                                view! { <EyeIcon /> }.into_any()
                            } else {
                                view! { <EyeOffIcon /> }.into_any()
                            }
                        }}
                    </button>
                    <button
                        class="icon-btn small"
                        disabled=move || store.folder.with(|folder| folder.is_none())
                        on:click=move |_| tree.spawn_load_root()
                        title="Refresh Explorer"
                        aria-label="refresh files"
                    >
                        <RefreshIcon />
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
                                                    "Retry"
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
                        if expanded {
                            view! { <span class="tree-chevron"><ChevronDown /></span> }.into_any()
                        } else {
                            view! { <span class="tree-chevron"><ChevronRight /></span> }.into_any()
                        }
                    } else {
                        view! { <span class="tree-chevron">{file_badge(&name)}</span> }.into_any()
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
