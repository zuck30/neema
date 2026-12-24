use leptos::prelude::*;

use crate::layout::{LayoutState, RegionId};
use crate::store::AppStore;
use crate::syntax::Language;

use super::region_header::RegionHeader;

#[component]
pub fn StatusBar() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let layout = expect_context::<LayoutState>();

    view! {
        <footer class="statusbar">
            <RegionHeader region=RegionId::StatusBar label="Status Bar" class="status-grip" />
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
                    (!layout.visible(RegionId::Explorer)).then(|| {
                        view! {
                            <button
                                type="button"
                                class="status-item status-button"
                                on:click=move |_| layout.toggle_region(RegionId::Explorer)
                                title="Show Explorer"
                            >
                                "Explorer"
                            </button>
                        }
                    })
                }}
                {move || {
                    (store.folder.get().is_some() && !layout.visible(RegionId::BottomPanel))
                        .then(|| {
                            view! {
                                <button
                                    type="button"
                                    class="status-item status-button"
                                    on:click=move |_| {
                                        store.show_terminal_panel(layout);
                                        store.focus_terminal_shortcut();
                                    }
                                    title="Show Terminal (⌘⇧J)"
                                >
                                    "Terminal"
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
