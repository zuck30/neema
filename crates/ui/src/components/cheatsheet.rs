use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::shortcuts::{ShortcutCategory, SHORTCUTS};

/// Searchable, read-only keyboard shortcut reference.
#[component]
pub fn Cheatsheet(open: RwSignal<bool>) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let dialog_ref = NodeRef::<leptos::html::Div>::new();

    Effect::new(move |_| {
        if open.get() {
            query.set(String::new());
            if let Some(input) = input_ref.get() {
                let _ = input.focus();
            }
        }
    });

    let on_dialog_keydown = move |event: web_sys::KeyboardEvent| {
        if event.key() == "Escape" {
            event.prevent_default();
            event.stop_propagation();
            open.set(false);
            return;
        }
        if event.key() != "Tab" {
            return;
        }
        let Some(dialog) = dialog_ref.get() else {
            return;
        };
        let Ok(nodes) = dialog.query_selector_all(
            "button:not(:disabled), input:not(:disabled), [href], [tabindex]:not([tabindex='-1'])",
        ) else {
            return;
        };
        let count = nodes.length();
        if count == 0 {
            event.prevent_default();
            return;
        }
        let active = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.active_element());
        let mut index = None;
        for i in 0..count {
            if let Some(node) = nodes.get(i) {
                if let Some(active) = active.as_ref() {
                    if node.is_same_node(Some(active)) {
                        index = Some(i);
                        break;
                    }
                }
            }
        }
        let next = if event.shift_key() {
            match index {
                Some(0) | None => count - 1,
                Some(i) => i - 1,
            }
        } else {
            match index {
                Some(i) if i + 1 < count => i + 1,
                _ => 0,
            }
        };
        event.prevent_default();
        if let Some(node) = nodes.get(next) {
            if let Ok(element) = node.dyn_into::<web_sys::HtmlElement>() {
                let _ = element.focus();
            }
        }
    };

    view! {
        <Show when=move || open.get()>
            <div class="palette-overlay cheatsheet-overlay">
                <button
                    type="button"
                    class="palette-backdrop cheatsheet-backdrop"
                    aria-label="Close keyboard cheatsheet"
                    tabindex="-1"
                    on:click=move |_| open.set(false)
                ></button>
                <div
                    node_ref=dialog_ref
                    class="cheatsheet-dialog"
                    role="dialog"
                    aria-modal="true"
                    aria-labelledby="cheatsheet-title"
                    aria-describedby="cheatsheet-description"
                    on:keydown=on_dialog_keydown
                >
                    <header class="cheatsheet-header">
                        <div class="cheatsheet-heading">
                            <h2 id="cheatsheet-title">"Keyboard shortcuts"</h2>
                            <p id="cheatsheet-description" class="cheatsheet-description">
                                "Search by key, action, note, or category."
                            </p>
                        </div>
                        <button
                            type="button"
                            class="cheatsheet-close"
                            aria-label="Close keyboard cheatsheet"
                            title="Close (Esc)"
                            on:click=move |_| open.set(false)
                        >
                            <span aria-hidden="true">"×"</span>
                        </button>
                    </header>

                    <div class="cheatsheet-search">
                        <label class="cheatsheet-search-label" for="cheatsheet-search-input">
                            "Search shortcuts"
                        </label>
                        <input
                            node_ref=input_ref
                            id="cheatsheet-search-input"
                            class="cheatsheet-search-input"
                            type="search"
                            placeholder="Type a key or action…"
                            aria-label="Search keyboard shortcuts"
                            aria-controls="cheatsheet-results"
                            autocomplete="off"
                            spellcheck="false"
                            prop:value=move || query.get()
                            on:input=move |event| query.set(event_target_value(&event))
                            on:keydown=move |event: web_sys::KeyboardEvent| {
                                if event.key() == "Escape" {
                                    event.prevent_default();
                                    event.stop_propagation();
                                    open.set(false);
                                }
                            }
                        />
                    </div>

                    <div class="cheatsheet-results" id="cheatsheet-results">
                        {move || {
                            let current_query = query.get();
                            let matching = SHORTCUTS
                                .iter()
                                .copied()
                                .filter(|shortcut| shortcut.matches_query(&current_query))
                                .collect::<Vec<_>>();

                            if matching.is_empty() {
                                return view! {
                                    <div class="cheatsheet-empty" role="status">
                                        <strong>"No matching shortcuts"</strong>
                                        <span>"Try a different key, action, or category."</span>
                                    </div>
                                }
                                    .into_any();
                            }

                            view! {
                                <div class="cheatsheet-groups">
                                    {ShortcutCategory::ALL
                                        .into_iter()
                                        .filter_map(|category| {
                                            let shortcuts = matching
                                                .iter()
                                                .copied()
                                                .filter(|shortcut| shortcut.category == category)
                                                .collect::<Vec<_>>();
                                            if shortcuts.is_empty() {
                                                return None;
                                            }
                                            let heading_id = format!(
                                                "cheatsheet-category-{}",
                                                category.slug(),
                                            );
                                            Some(view! {
                                                <section
                                                    class="cheatsheet-category"
                                                    data-category=category.slug()
                                                    aria-labelledby=heading_id.clone()
                                                >
                                                    <h3 class="cheatsheet-category-title" id=heading_id.clone()>
                                                        {category.label()}
                                                    </h3>
                                                    <ul class="cheatsheet-list">
                                                        {shortcuts
                                                            .into_iter()
                                                            .map(|shortcut| view! {
                                                                <li class="cheatsheet-item">
                                                                    <kbd class="cheatsheet-chord">{shortcut.chord}</kbd>
                                                                    <div class="cheatsheet-copy">
                                                                        <span class="cheatsheet-action">{shortcut.action}</span>
                                                                        {(!shortcut.note.is_empty()).then(|| view! {
                                                                            <span class="cheatsheet-note">{shortcut.note}</span>
                                                                        })}
                                                                    </div>
                                                                </li>
                                                            })
                                                            .collect_view()}
                                                    </ul>
                                                </section>
                                            })
                                        })
                                        .collect_view()}
                                </div>
                            }
                                .into_any()
                        }}
                    </div>

                    <footer class="cheatsheet-footer">
                        <span><kbd>"Esc"</kbd>" to close"</span>
                        <span>{SHORTCUTS.len()}" shortcuts"</span>
                    </footer>
                </div>
            </div>
        </Show>
    }
}
