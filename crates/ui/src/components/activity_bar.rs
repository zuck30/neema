use leptos::prelude::*;

use crate::layout::{LayoutState, RegionId, SettingsTab};
use crate::store::{AppStore, SidebarView};

use super::region_header::RegionHeader;

#[component]
pub fn ActivityBar() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let layout = expect_context::<LayoutState>();

    let toggle_view = move |view: SidebarView| {
        if store.sidebar_view.get_untracked() == view {
            layout.toggle_sidebar();
            return;
        }
        match view {
            SidebarView::Explorer => store.show_explorer(),
            SidebarView::Search => store.show_search(),
        }
        if !layout.visible(RegionId::Explorer) {
            layout.toggle_region(RegionId::Explorer);
        }
    };

    view! {
        <nav class="activitybar" aria-label="primary">
            <RegionHeader region=RegionId::ActivityBar label="Activity Bar" class="activity-grip" />
            <button
                class="activity-btn"
                class:active=move || {
                    layout.visible(RegionId::Explorer)
                        && store.sidebar_view.get() == SidebarView::Explorer
                }
                on:click=move |_| toggle_view(SidebarView::Explorer)
                title="Explorer"
                aria-label="toggle explorer"
            >
                <img class="flaticon" src="/flaticon-explorer.png" alt="" />
            </button>
            <button
                class="activity-btn"
                class:active=move || {
                    layout.visible(RegionId::Explorer)
                        && store.sidebar_view.get() == SidebarView::Search
                }
                on:click=move |_| toggle_view(SidebarView::Search)
                title="Search (⌘⇧F)"
                aria-label="search files"
            >
                <img class="flaticon" src="/flaticon-search.png" alt="" />
            </button>
            <button
                class="activity-btn"
                class:active=move || {
                    store.folder.get().is_some() && layout.visible(RegionId::BottomPanel)
                }
                disabled=move || store.folder.get().is_none()
                on:click=move |_| {
                    store.show_terminal_panel(layout);
                    store.focus_terminal_shortcut();
                }
                title=move || {
                    if layout.visible(RegionId::BottomPanel) {
                        "Focus Terminal (⌘`)"
                    } else {
                        "Show Terminal (⌘⇧J)"
                    }
                }
                aria-label="toggle terminal"
            >
                <img class="flaticon" src="/flaticon-terminal.png" alt="" />
            </button>
            <button
                class="activity-btn"
                class:active=move || layout.settings_open.get()
                on:click=move |_| layout.open_settings(SettingsTab::Appearance)
                title="Preferences (⌘,)"
                aria-label="open preferences"
            >
                <img class="flaticon" src="/flaticon-preferences.png" alt="" />
            </button>
        </nav>
    }
}
