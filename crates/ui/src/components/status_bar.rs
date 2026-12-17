use leptos::prelude::*;

use crate::store::AppStore;
use crate::syntax::Language;

#[component]
pub fn StatusBar() -> impl IntoView {
    let store = expect_context::<AppStore>();

    view! {
        <footer class="statusbar">
            <div class="status-left">
                {move || {
                    let folder = store.folder.get()?;
                    let branch = folder.git_branch?;
                    Some(
                        view! {
                            <span class="status-item" title="git branch">
                                <img class="flaticon" src="/flaticon-git.png" alt="" />
                                <span>{branch}</span>
                                {folder
                                    .git_dirty
                                    .then(|| view! { <span class="status-dirty" title="uncommitted changes"></span> })}
                            </span>
                        }
                        .into_any(),
                    )
                }}
                {move || {
                    (!store.sidebar_visible.get()).then(|| {
                        view! {
                            <button
                                class="status-item status-button"
                                on:click=move |_| store.toggle_sidebar()
                                title="Show Explorer"
                            >
                                "Explorer"
                            </button>
                        }
                    })
                }}
            </div>
            <span class="status-spacer"></span>
            <div class="status-right">
                {move || {
                    let tab = store.editor.active_tab.get()?;
                    if tab.loading || tab.error.is_some() {
                        return None;
                    }
                    if let Some(kind) = tab.asset_kind {
                        return Some(
                            view! {
                                <span class="status-group">
                                    <span class="status-item">{kind.label()}</span>
                                </span>
                            }
                            .into_any(),
                        );
                    }
                    let language = Language::from_path(&tab.path);
                    let dirty = tab.dirty;
                    Some(
                        view! {
                            <span class="status-group">
                                <span class="status-item" title="cursor position">
                                    {move || format!("Ln {}, Col {}", store.editor.cursor_line.get(), store.editor.cursor_col.get())}
                                </span>
                                <span class="status-item">"Spaces: 4"</span>
                                <span class="status-item">"UTF-8"</span>
                                <span class="status-item">{language.label()}</span>
                                {dirty
                                    .then(|| view! { <span class="status-item status-dirty-label">"unsaved"</span> })}
                            </span>
                        }
                        .into_any(),
                    )
                }}
            </div>
        </footer>
    }
}
