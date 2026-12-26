use leptos::prelude::*;

use crate::layout::LayoutState;
use crate::store::AppStore;
use crate::ui_state::WorkbenchUiState;

use super::icons::FolderIcon;

#[component]
pub fn WelcomeScreen() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let layout = expect_context::<LayoutState>();
    let ui = expect_context::<WorkbenchUiState>();

    view! {
        <main class="welcome dashboard">
            <div class="welcome-inner dashboard-inner">
                <div class="dashboard-kicker"><span></span>"A QUIET PLACE TO BUILD"<span></span></div>
                <div class="dashboard-brand-row">
                    <img class="welcome-logo" src="/app-icon.png" alt="" />
                    <div class="dashboard-wordmark" aria-label="Neema">
                        <span>"n"</span><span>"e"</span><span>"e"</span><span>"m"</span><span>"a"</span>
                    </div>
                </div>
                <p class="dashboard-tagline">"A minimal rust workbench for files, code and CLI agents."</p>
                {move || {
                    if !store.bootstrapped.get() {
                        return view! { <p class="dashboard-loading"><span class="dashboard-pulse"></span>"Opening workspace…"</p> }.into_any();
                    }
                    let recents = store.recent_folders.get();
                    view! {
                        <div class="dashboard-open-actions">
                            <button type="button" class="dashboard-open-folder" on:click=move |_| store.pick_folder_flow()>
                                <span class="dashboard-open-plus">"+"</span>
                                <span><strong>"Open a folder"</strong><small>"Choose a project or drop it anywhere"</small></span>
                                <kbd>"⌘O"</kbd>
                            </button>
                            <div class="dashboard-secondary-actions">
                                <button type="button" on:click=move |_| layout.open_theme_picker()>"Color themes"</button>
                                <button type="button" on:click=move |_| ui.cheatsheet_open.set(true)>"Keyboard shortcuts"</button>
                            </div>
                        </div>
                        {(!recents.is_empty()).then(|| {
                            view! {
                                <div class="dashboard-recents welcome-recents">
                                    <span class="dashboard-section-label">"RECENT PROJECTS"</span>
                                    <div>
                                        {recents.into_iter().take(5).map(|path| {
                                            let target = path.clone();
                                            let title = path.clone();
                                            let name = path.rsplit('/').next().unwrap_or(path.as_str()).to_owned();
                                            view! {
                                                <button type="button" title=title on:click=move |_| store.open_folder_flow(target.clone())>
                                                    <FolderIcon />
                                                    <span>{name}</span>
                                                    <small>{path}</small>
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                            }
                        })}
                    }
                    .into_any()
                }}
                <div class="dashboard-foot"><span class="dashboard-pulse"></span>"Local first · no telemetry · your tools"</div>
            </div>
        </main>
    }
}
