use leptos::ev;
use leptos::prelude::*;

use crate::components::activity_bar::ActivityBar;
use crate::components::editor_pane::EditorPane;
use crate::components::file_tree::FileTree;
use crate::components::status_bar::StatusBar;
use crate::components::terminal_pane::TerminalPane;
use crate::components::title_bar::TitleBar;
use crate::components::toast::ToastView;
use crate::components::welcome::WelcomeScreen;
use crate::store::AppStore;

#[component]
pub fn App() -> impl IntoView {
    let store = AppStore::new();
    provide_context(store);
    store.start();

    let key_listener = window_event_listener(ev::keydown, move |event| {
        handle_shortcut(store, &event);
    });
    on_cleanup(move || key_listener.remove());

    view! {
        <div class="app-shell">
            <TitleBar />

            <div class="workbench">
                <ActivityBar />
                {move || {
                    store
                        .sidebar_visible
                        .get()
                        .then(|| view! { <FileTree /> })
                }}
                <main class="main-area">
                    <Show
                        when=move || store.folder.get().is_some()
                        fallback=move || view! { <WelcomeScreen /> }
                    >
                        <div class="workspace-column">
                            {move || {
                                let show_editor = !store.alternate_screen.get()
                                    && !store.terminal_maximized.get();
                                show_editor.then(|| view! { <EditorPane /> })
                            }}
                            <TerminalPane />
                        </div>
                    </Show>
                </main>
            </div>

            <StatusBar />
            <ToastView />

            {move || {
                store
                    .busy
                    .get()
                    .then(|| view! { <div class="busy-strip" aria-hidden="true"></div> })
            }}

            {move || {
                store.drag_active.get().then(|| {
                    view! {
                        <div class="drop-overlay">
                            <div class="drop-card">"Drop a folder to open"</div>
                        </div>
                    }
                })
            }}
        </div>
    }
}

fn handle_shortcut(store: AppStore, event: &web_sys::KeyboardEvent) {
    let key = event.key().to_lowercase();
    if key == "escape" && store.recent_menu_open.get_untracked() {
        event.prevent_default();
        store.recent_menu_open.set(false);
        return;
    }
    if key == "escape" && store.composer_history_open.get_untracked() {
        event.prevent_default();
        store.composer_history_open.set(false);
        return;
    }
    if !event.meta_key() || event.alt_key() || event.ctrl_key() {
        return;
    }
    let shift = event.shift_key();
    let code = event.code();

    if key == "o" {
        event.prevent_default();
        if !event.repeat() {
            if shift {
                store.reopen_last_folder();
            } else {
                store.pick_folder_flow();
            }
        }
    } else if code == "Backquote" || key == "`" {
        event.prevent_default();
        if !event.repeat() {
            store.focus_terminal_shortcut();
        }
    } else if key == "p" && shift {
        if store.alternate_screen.get_untracked() {
            return;
        }
        event.prevent_default();
        if !event.repeat() {
            store.focus_composer_shortcut();
        }
    } else if key == "k" && !shift {
        if store.alternate_screen.get_untracked() {
            return;
        }
        event.prevent_default();
        if !event.repeat() {
            store.clear_terminal_shortcut();
        }
    } else if key == "s" && !shift && store.editor.active_is_dirty() {
        event.prevent_default();
        if !event.repeat() {
            store.save_file();
        }
    } else if key == "b" && !shift {
        if store.alternate_screen.get_untracked() {
            return;
        }
        event.prevent_default();
        if !event.repeat() {
            store.toggle_sidebar();
        }
    } else if code == "KeyJ" && !shift {
        if store.alternate_screen.get_untracked() {
            return;
        }
        event.prevent_default();
        if !event.repeat() {
            store.toggle_terminal_maximized();
        }
    }
}
