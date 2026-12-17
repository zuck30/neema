use leptos::prelude::*;

use crate::store::AppStore;

use super::icons::FolderIcon;

#[component]
pub fn WelcomeScreen() -> impl IntoView {
    let store = expect_context::<AppStore>();

    view! {
        <main class="welcome">
            <div class="welcome-inner">
                <div class="welcome-brand">
                    <img class="welcome-logo" src="/app-icon.png" alt="" />
                    <span>"neema"</span>
                </div>
                <p class="welcome-tagline">
                    "A calm terminal and file tree for your repos."
                </p>
                {move || {
                    if !store.bootstrapped.get() {
                        return view! { <p class="muted">"Opening workspace…"</p> }.into_any();
                    }
                    let recents = store.recent_folders.get();
                    view! {
                        <div class="welcome-start">
                            <img
                                class="welcome-folder"
                                src="/folder_dark.png"
                                alt="Open Folder"
                                title="Open Folder (⌘O)"
                                role="button"
                                tabindex="0"
                                on:click=move |_| store.pick_folder_flow()
                                on:keydown=move |event: web_sys::KeyboardEvent| {
                                    if event.key() == "Enter" || event.key() == " " {
                                        event.prevent_default();
                                        store.pick_folder_flow();
                                    }
                                }
                            />
                            <span class="welcome-hint">"or drop a folder into the window · ⌘O"</span>
                        </div>
                        {(!recents.is_empty()).then(|| {
                            view! {
                                <div class="welcome-recent">
                                    <div class="welcome-section-title">"Recent"</div>
                                    {recents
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
                                                    class="recent-item"
                                                    title=title
                                                    on:click=move |_| store.open_folder_flow(target.clone())
                                                >
                                                    <FolderIcon />
                                                    <span class="recent-name">{name}</span>
                                                    <span class="recent-path">{path}</span>
                                                </button>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            }
                        })}
                    }
                    .into_any()
                }}
            </div>
        </main>
    }
}
