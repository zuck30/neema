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

    Effect::new(move |_| {
        if !layout.theme_picker_open.get() {
            return;
        }
        let index = selected.get();
        query.track();
        if let Some(option) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id(&format!("theme-option-{index}")))
        {
            option.scroll_into_view();
        }
    });

    let filtered = move || {
        let needle = query.get().to_lowercase();
        ThemeTokens::builtin_names()
            .into_iter()
            .filter(|name| {
                needle.is_empty()
                    || name.to_lowercase().contains(&needle)
                    || ThemeTokens::collection(name)
                        .to_lowercase()
                        .contains(&needle)
            })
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
                        aria-activedescendant=move || {
                            let items = filtered();
                            if items.is_empty() {
                                None
                            } else {
                                let index = selected.get().min(items.len() - 1);
                                Some(format!("theme-option-{index}"))
                            }
                        }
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
                    <div
                        class="palette-list theme-gallery"
                        id="theme-picker-list"
                        role="listbox"
                    >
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
                            let mut previous_collection = None;
                            items
                                .into_iter()
                                .enumerate()
                                .map(move |(index, name)| {
                                    let collection = ThemeTokens::collection(name);
                                    let starts_collection = previous_collection != Some(collection);
                                    previous_collection = Some(collection);
                                    let tokens = ThemeTokens::builtin(name)
                                        .expect("listed built-in theme must resolve");
                                    let is_active = name == active_name;
                                    let is_selected = index == current_index;
                                    let swatches = [
                                        tokens.surfaces.bg.as_str(),
                                        tokens.accent.accent.as_str(),
                                        tokens.semantic.error.as_str(),
                                        tokens.semantic.success.as_str(),
                                        tokens.semantic.warning.as_str(),
                                        tokens.syntax.function.as_str(),
                                        tokens.syntax.keyword.as_str(),
                                    ];
                                    view! {
                                        <>
                                            {starts_collection.then(|| view! {
                                                <div class="theme-collection-heading" role="presentation">
                                                    {collection}
                                                </div>
                                            })}
                                            <button
                                                type="button"
                                                id=format!("theme-option-{index}")
                                                class="palette-item theme-item theme-card"
                                                class:selected=is_selected
                                                class:active-theme=is_active
                                                role="option"
                                                aria-selected=if is_selected { "true" } else { "false" }
                                                tabindex=if is_selected { "0" } else { "-1" }
                                                on:click=move |_| {
                                                    layout.preview_theme(name);
                                                    layout.accept_theme_picker();
                                                }
                                            >
                                                <span class="theme-card-heading">
                                                    <span class="theme-check" aria-hidden="true">
                                                        {if is_active { "✓" } else { "" }}
                                                    </span>
                                                    <span class="theme-name">{name}</span>
                                                    <span class="theme-collection">{collection}</span>
                                                </span>
                                                <span
                                                    class="theme-mini-editor"
                                                    style=format!(
                                                        "background-color:{};border-color:{};color:{}",
                                                        tokens.surfaces.bg,
                                                        tokens.borders.border,
                                                        tokens.text.text,
                                                    )
                                                    aria-hidden="true"
                                                >
                                                    <span
                                                        class="theme-mini-editor-bar"
                                                        style=format!(
                                                            "background-color:{}",
                                                            tokens.surfaces.bg_elevated,
                                                        )
                                                    >
                                                        <span
                                                            class="theme-mini-editor-dot"
                                                            style=format!(
                                                                "background-color:{}",
                                                                tokens.semantic.error,
                                                            )
                                                        ></span>
                                                        <span
                                                            class="theme-mini-editor-dot"
                                                            style=format!(
                                                                "background-color:{}",
                                                                tokens.semantic.warning,
                                                            )
                                                        ></span>
                                                        <span
                                                            class="theme-mini-editor-dot"
                                                            style=format!(
                                                                "background-color:{}",
                                                                tokens.semantic.success,
                                                            )
                                                        ></span>
                                                    </span>
                                                    <span class="theme-mini-editor-code">
                                                        <span class="theme-mini-editor-line">
                                                            <span style=format!("color:{}", tokens.syntax.keyword)>
                                                                "fn "
                                                            </span>
                                                            <span style=format!("color:{}", tokens.syntax.function)>
                                                                "theme"
                                                            </span>
                                                            <span style=format!("color:{}", tokens.syntax.punctuation)>
                                                                "()"
                                                            </span>
                                                        </span>
                                                        <span class="theme-mini-editor-line">
                                                            <span style=format!("color:{}", tokens.syntax.ty)>
                                                                "  let "
                                                            </span>
                                                            <span style=format!("color:{}", tokens.syntax.operator)>
                                                                "color = "
                                                            </span>
                                                            <span style=format!("color:{}", tokens.syntax.string)>
                                                                "\"palette\""
                                                            </span>
                                                        </span>
                                                    </span>
                                                </span>
                                                <span class="theme-swatches" aria-hidden="true">
                                                    {swatches
                                                        .into_iter()
                                                        .map(|color| view! {
                                                            <span
                                                                class="theme-swatch"
                                                                style=format!("background-color:{color}")
                                                            ></span>
                                                        })
                                                        .collect_view()}
                                                </span>
                                            </button>
                                        </>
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
