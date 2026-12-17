use leptos::prelude::*;

use crate::store::AppStore;

use super::icons::{HistoryIcon, RunIcon};

#[component]
pub fn CommandComposer() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let seen_nonce = StoredValue::new(store.focus_composer.get_untracked());

    Effect::new(move |_| {
        let nonce = store.focus_composer.get();
        if nonce != seen_nonce.get_value() {
            seen_nonce.set_value(nonce);
            if let Some(input) = input_ref.get() {
                let _ = input.focus();
                input.select();
            }
        }
    });

    let on_keydown = move |event: web_sys::KeyboardEvent| match event.key().as_str() {
        "Enter" => {
            event.prevent_default();
            store.submit_command();
        }
        "ArrowUp" => {
            event.prevent_default();
            store.history_previous();
        }
        "ArrowDown" => {
            event.prevent_default();
            store.history_next();
        }
        "Escape" => {
            store.composer_history_open.set(false);
        }
        _ => {}
    };

    view! {
        <section class="composer">
            {move || {
                store.composer_history_open.get().then(|| {
                    let entries = store.history.get().recent_for_menu(12);
                    view! {
                        <div class="history-popover">
                            <div class="history-head">
                                <span>"History"</span>
                                <button
                                    class="btn-ghost small"
                                    on:click=move |_| store.composer_history_open.set(false)
                                >
                                    "Close"
                                </button>
                            </div>
                            {if entries.is_empty() {
                                view! { <div class="history-empty">"No history yet"</div> }.into_any()
                            } else {
                                entries
                                    .into_iter()
                                    .map(|command| {
                                        let target = command.clone();
                                        let title = command.clone();
                                        view! {
                                            <button
                                                class="history-item"
                                                title=title
                                                on:click=move |_| store.use_history_entry(target.clone())
                                            >
                                                {command}
                                            </button>
                                        }
                                    })
                                    .collect_view()
                                    .into_any()
                            }}
                        </div>
                    }
                })
            }}
            <div class="composer-row">
                <span class="composer-prompt" aria-hidden="true">"$"</span>
                <input
                    node_ref=input_ref
                    class="composer-input"
                    type="text"
                    prop:value=move || store.composer_input.get()
                    placeholder="Type a command…"
                    autocomplete="off"
                    autocapitalize="off"
                    spellcheck="false"
                    aria-label="command input"
                    on:input=move |event| store.composer_input.set(event_target_value(&event))
                    on:keydown=on_keydown
                />
                <button
                    class="composer-icon-btn"
                    class:active=move || store.composer_history_open.get()
                    on:click=move |_| store.toggle_history_menu()
                    title="Command History"
                    aria-label="command history"
                >
                    <HistoryIcon />
                </button>
                <button
                    class="composer-icon-btn composer-run-btn"
                    disabled=move || {
                        store.composer_input.with(|text| text.trim().is_empty())
                            || !store.shell_status.get().is_running()
                    }
                    on:click=move |_| store.submit_command()
                    title="Run Command (Enter)"
                    aria-label="run command"
                >
                    <RunIcon />
                </button>
            </div>
            <div class="composer-meta">
                <span
                    class="composer-cwd"
                    title=move || store.folder.get().map(|folder| folder.root).unwrap_or_default()
                >
                    {move || store.folder.get().map(|folder| folder.root).unwrap_or_default()}
                </span>
                <span class="composer-shell">
                    {move || format!("{} · {}", store.shell_name.get(), store.shell_status.get().label())}
                </span>
            </div>
        </section>
    }
}
