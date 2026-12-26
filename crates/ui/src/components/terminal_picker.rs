use leptos::prelude::*;

use crate::layout::LayoutState;
use crate::store::{AppStore, ShellStatus};

#[component]
pub fn TerminalPicker(open: RwSignal<bool>) -> impl IntoView {
    let store = expect_context::<AppStore>();
    let layout = expect_context::<LayoutState>();

    let focus = move |key: u32| {
        store.set_active_terminal(key);
        store.show_terminal_panel(layout);
        open.set(false);
        store.focus_terminal_shortcut();
    };

    view! {
        <Show when=move || open.get()>
            <div class="palette-overlay terminal-picker-overlay">
                <button
                    type="button"
                    class="palette-backdrop"
                    aria-label="Close terminal picker"
                    on:click=move |_| open.set(false)
                ></button>
                <div class="palette-dialog terminal-picker-dialog" role="dialog" aria-modal="true" aria-label="Terminal picker">
                    <div class="terminal-picker-head">
                        <div>
                            <span class="picker-eyebrow">"TERMINALS"</span>
                            <h2>"Choose a session"</h2>
                        </div>
                        <button
                            type="button"
                            class="btn-ghost small"
                            on:click=move |_| {
                                store.show_terminal_panel(layout);
                                store.split_terminal();
                                open.set(false);
                                store.focus_terminal_shortcut();
                            }
                        >
                            "+ New split"
                        </button>
                    </div>
                    <div class="terminal-picker-list" role="listbox" aria-label="Open terminals">
                        {move || {
                            let active = store.active_terminal.get();
                            store
                                .terminals
                                .get()
                                .into_iter()
                                .enumerate()
                                .map(|(index, pane)| {
                                    let key = pane.key;
                                    let status = pane.status.get();
                                    let session = pane.session_id.get();
                                    view! {
                                        <button
                                            type="button"
                                            class="terminal-picker-item"
                                            class:active=key == active
                                            role="option"
                                            aria-selected=if key == active { "true" } else { "false" }
                                            on:click=move |_| focus(key)
                                        >
                                            <span class="terminal-picker-index">{format!("{:02}", index + 1)}</span>
                                            <span class="terminal-picker-icon">
                                                <img class="flaticon" src="/flaticon-terminal.png" alt="" />
                                            </span>
                                            <span class="terminal-picker-copy">
                                                <strong>{format!("Terminal {}", index + 1)}</strong>
                                                <span>
                                                    {session.map_or_else(
                                                        || "Not started".to_owned(),
                                                        |id| format!("{} · session {id}", store.shell_name.get()),
                                                    )}
                                                </span>
                                            </span>
                                            <span
                                                class="terminal-picker-status"
                                                class:running=matches!(status, ShellStatus::Running)
                                            >
                                                {status.label()}
                                            </span>
                                        </button>
                                    }
                                })
                                .collect_view()
                        }}
                    </div>
                    <div class="terminal-picker-foot">
                        <span>"Persistent sessions · select to reveal and focus"</span>
                        <kbd>"Esc"</kbd>
                    </div>
                </div>
            </div>
        </Show>
    }
}
