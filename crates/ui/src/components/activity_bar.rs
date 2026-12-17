use leptos::prelude::*;

use crate::store::AppStore;

#[component]
pub fn ActivityBar() -> impl IntoView {
    let store = expect_context::<AppStore>();

    view! {
        <nav class="activitybar" aria-label="primary">
            <button
                class="activity-btn"
                class:active=move || store.sidebar_visible.get()
                on:click=move |_| store.toggle_sidebar()
                title="Explorer"
                aria-label="toggle explorer"
            >
                <img class="flaticon" src="/flaticon-explorer.png" alt="" />
            </button>
            <button
                class="activity-btn"
                disabled=move || store.folder.get().is_none()
                on:click=move |_| store.focus_terminal_shortcut()
                title="Terminal (⌘F)"
                aria-label="focus terminal"
            >
                <img class="flaticon" src="/flaticon-terminal.png" alt="" />
            </button>
        </nav>
    }
}
