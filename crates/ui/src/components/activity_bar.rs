use leptos::prelude::*;

use crate::layout::{LayoutState, RegionId, SettingsTab};
use crate::store::AppStore;

use super::region_header::RegionHeader;

#[component]
pub fn ActivityBar() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let layout = expect_context::<LayoutState>();

    view! {
        <nav class="activitybar" aria-label="primary">
            <RegionHeader region=RegionId::ActivityBar label="Activity Bar" class="activity-grip" />
            <button
                class="activity-btn"
                class:active=move || layout.visible(RegionId::Explorer)
                on:click=move |_| layout.toggle_sidebar()
                title="Explorer"
                aria-label="toggle explorer"
            >
                <img class="flaticon" src="/flaticon-explorer.png" alt="" />
            </button>
            <button
                class="activity-btn"
                disabled=move || store.folder.get().is_none()
                on:click=move |_| store.focus_terminal_shortcut()
                title="Terminal (⌘`)"
                aria-label="focus terminal"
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
