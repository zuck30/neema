use leptos::prelude::*;

use crate::layout::{LayoutState, ThemeTokens};

#[component]
pub fn ThemePicker() -> impl IntoView {
    let layout = expect_context::<LayoutState>();
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let query = RwSignal::new(String::new());
    let selected = RwSignal::new(0_usize);

    Effect::new(move |_| {
        if layout.theme_picker_open.get() {
            query.set(String::new());
            let current = layout
                .layout
                .with_untracked(|layout| layout.theme_name.clone());
            let index = ThemeTokens::builtin_names()
                .iter()
                .position(|name| *name == current)
                .unwrap_or(0);
            selected.set(index);
            if let Some(input) = input_ref.get() {
                let _ = input.focus();
            }
        }
    });

    let filtered = move || {
        let needle = query.get().to_lowercase();
        ThemeTokens::builtin_names()
            .into_iter()
            .filter(|name| needle.is_empty() || name.to_lowercase().contains(&needle))
            .collect::<Vec<_>>()
    };

    let preview_at = move |index: usize| {
        let items = filtered();
        if items.is_empty() {
            return;
        }
        let index = index.min(items.len() - 1);
        selected.set(index);
        layout.preview_theme(items[index]);
    };

    let move_selection = move |delta: isize| {
        let items = filtered();
        if items.is_empty() {
            return;
        }
        let current = selected.get_untracked().min(items.len() - 1) as isize;
        let len = items.len() as isize;
        let next = ((current + delta) % len + len) % len;
        preview_at(next as usize);
    };

    let accept_selected = move || {
        let items = filtered();
        if !items.is_empty() {
            let index = selected.get_untracked().min(items.len() - 1);
            layout.preview_theme(items[index]);
            layout.accept_theme_picker();
        }
    };

    view! {
        <Show when=move || layout.theme_picker_open.get()>
            <div class="palette-overlay theme-picker-overlay">
                <button
                    type="button"
                    class="palette-backdrop"
                    aria-label="close color theme picker"
                    on:click=move |_| layout.cancel_theme_picker()
                ></button>
                <div
                    class="palette-dialog theme-picker-dialog"
                    role="dialog"
                    aria-modal="true"
                    aria-label="Color theme"
                >
                    <input
                        node_ref=input_ref
                        class="palette-input"
                        type="text"
                        role="combobox"
                        aria-expanded="true"
                        aria-controls="theme-picker-list"
                        aria-label="Search color themes"
                        placeholder="Select Color Theme (Up/Down keys to preview)"
                        autocomplete="off"
                        spellcheck="false"
                        prop:value=move || query.get()
                        on:input=move |event| {
                            query.set(event_target_value(&event));
                            selected.set(0);
                        }
                        on:keydown=move |event: web_sys::KeyboardEvent| match event.key().as_str() {
                            "ArrowDown" => {
                                event.prevent_default();
                                move_selection(1);
                            }
                            "ArrowUp" => {
                                event.prevent_default();
                                move_selection(-1);
                            }
                            "Enter" => {
                                event.prevent_default();
                                event.stop_propagation();
                                accept_selected();
                            }
                            "Escape" => {
                                event.prevent_default();
                                event.stop_propagation();
                                layout.cancel_theme_picker();
                            }
                            _ => {}
                        }
                    />
                    <div class="palette-list" id="theme-picker-list" role="listbox">
                        {move || {
                            let items = filtered();
                            if items.is_empty() {
                                return view! {
                                    <div class="palette-empty">"No matching themes"</div>
                                }
                                .into_any();
                            }
                            let current_index = selected.get().min(items.len() - 1);
                            let active_name = layout
                                .layout
                                .with(|layout| layout.theme_name.clone());
                            items
                                .into_iter()
                                .enumerate()
                                .map(|(index, name)| {
                                    let is_active = name == active_name;
                                    view! {
                                        <button
                                            type="button"
                                            class="palette-item theme-item"
                                            class:selected=index == current_index
                                            class:active-theme=is_active
                                            role="option"
                                            aria-selected=if index == current_index { "true" } else { "false" }
                                            on:click=move |_| {
                                                layout.preview_theme(name);
                                                layout.accept_theme_picker();
                                            }
                                        >
                                            <span class="theme-check" aria-hidden="true">
                                                {if is_active { "✓" } else { "" }}
                                            </span>
                                            <span>{name}</span>
                                        </button>
                                    }
                                })
                                .collect_view()
                                .into_any()
                        }}
                    </div>
                </div>
            </div>
        </Show>
    }
}
