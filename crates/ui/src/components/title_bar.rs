use leptos::prelude::*;

use crate::layout::{LayoutState, RegionId};
use crate::store::AppStore;

use super::icons::{FolderIcon, HistoryIcon, OpenFolderIcon};
use super::region_header::RegionHeader;

#[component]
pub fn TitleBar() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let layout = expect_context::<LayoutState>();

    view! {
        <header class="titlebar" data-tauri-drag-region="">
            <div class="titlebar-left" data-tauri-drag-region="">
                <RegionHeader region=RegionId::TitleBar label="Title Bar" class="titlebar-grip" />
                <img class="titlebar-logo" src="/app-icon.png" alt="" data-tauri-drag-region="" />
                <button
                    class="icon-btn"
                    on:click=move |_| store.pick_folder_flow()
                    title="Open Folder (⌘O)"
                    aria-label="open folder"
                >
                    <OpenFolderIcon />
                </button>
            </div>

            <div class="titlebar-center" data-tauri-drag-region="">
                <button
                    class="command-center"
                    on:click=move |_| {
                        if store.recent_folders.with(|folders| !folders.is_empty()) {
                            store.recent_menu_open.update(|open| *open = !*open);
                        } else {
                            store.pick_folder_flow();
                        }
                    }
                    title=move || {
                        store
                            .folder
                            .get()
                            .map(|folder| folder.root)
                            .unwrap_or_else(|| "Open a folder".into())
                    }
                >
                    <FolderIcon />
                    <span class="command-center-title">
                        {move || store.folder.get().map(|folder| folder.name).unwrap_or_else(|| "neema".into())}
                    </span>
                    <span class="command-center-path">
                        {move || store.folder.get().map(|folder| folder.root).unwrap_or_default()}
                    </span>
                </button>
            </div>

            <div class="titlebar-right" data-tauri-drag-region="">
                <button
                    class="icon-btn"
                    class:active=move || layout.visible(RegionId::BottomPanel)
                    disabled=move || store.folder.get().is_none()
                    on:click=move |_| store.toggle_terminal_panel(layout)
                    title=move || {
                        if layout.visible(RegionId::BottomPanel) {
                            "Hide Terminal (⌘⇧J)"
                        } else {
                            "Show Terminal (⌘⇧J)"
                        }
                    }
                    aria-label="toggle terminal panel"
                >
                    <img class="flaticon" src="/flaticon-terminal.png" alt="" />
                </button>
                <button
                    class="icon-btn"
                    disabled=move || store.recent_folders.with(|folders| folders.is_empty())
                    on:click=move |_| store.recent_menu_open.update(|open| *open = !*open)
                    title="Recent Folders"
                    aria-label="recent folders"
                >
                    <HistoryIcon />
                </button>
            </div>

            {move || {
                store.recent_menu_open.get().then(|| {
                    view! {
                        <div class="menu-layer">
                            <button
                                class="menu-backdrop"
                                aria-label="close recent folders"
                                on:click=move |_| store.recent_menu_open.set(false)
                            ></button>
                            <div class="menu-panel" role="menu">
                                <div class="menu-title">"Recent Folders"</div>
                                {move || {
                                    store
                                        .recent_folders
                                        .get()
                                        .into_iter()
                                        .map(|path| {
                                            let target = path.clone();
                                            let title = path.clone();
                                            let name = path
                                                .rsplit('/')
                                                .next()
                                                .unwrap_or(path.as_str())
                                                .to_owned();
                                            view! {
                                                <button
                                                    class="menu-item"
                                                    role="menuitem"
                                                    title=title
                                                    on:click=move |_| {
                                                        store.recent_menu_open.set(false);
                                                        store.open_folder_flow(target.clone());
                                                    }
                                                >
                                                    <span class="menu-item-head">
                                                        <FolderIcon />
                                                        <span class="menu-item-name">{name}</span>
                                                    </span>
                                                    <span class="menu-item-path">{path}</span>
                                                </button>
                                            }
                                        })
                                        .collect_view()
                                }}
                            </div>
                        </div>
                    }
                })
            }}
        </header>
    }
}
