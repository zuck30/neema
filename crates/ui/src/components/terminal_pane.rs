use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

use crate::bridge;
use crate::store::{AppStore, ShellStatus};

#[component]
pub fn TerminalPane() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let terminal_ref = NodeRef::<leptos::html::Div>::new();

    Effect::new(move |_| {
        if store.terminal_ready.get_untracked() {
            return;
        }
        let Some(container) = terminal_ref.get() else {
            return;
        };
        let on_data = Closure::<dyn FnMut(String)>::new(move |data: String| {
            store.send_raw_input(data);
        });
        let on_resize = Closure::<dyn FnMut(u32, u32)>::new(move |cols: u32, rows: u32| {
            let cols = cols.clamp(1, u32::from(u16::MAX)) as u16;
            let rows = rows.clamp(1, u32::from(u16::MAX)) as u16;
            store.on_terminal_resize(cols, rows);
        });
        let on_alternate = Closure::<dyn FnMut(bool)>::new(move |alternate: bool| {
            store.on_alternate_screen(alternate);
        });
        let mounted = bridge::mount_terminal(
            &container,
            on_data.as_ref().unchecked_ref(),
            on_resize.as_ref().unchecked_ref(),
            on_alternate.as_ref().unchecked_ref(),
        );
        if mounted {
            on_data.forget();
            on_resize.forget();
            on_alternate.forget();
            store.on_terminal_ready();
        }
    });

    view! {
        <section class="terminal-pane">
            <header class="panel-header">
                <div class="panel-tabs">
                    <span class="panel-tab">"Terminal"</span>
                </div>
                <div class="panel-actions">
                    <span class="panel-meta">
                        {move || {
                            let shell = store.shell_name.get();
                            match store.shell_status.get() {
                                ShellStatus::Idle => format!("{shell} is idle"),
                                ShellStatus::Starting => format!("{shell} is starting"),
                                ShellStatus::Running => format!("{shell} is running"),
                                ShellStatus::Exited(_) => format!("{shell} exited"),
                                ShellStatus::Failed(_) => format!("{shell} failed to start"),
                            }
                        }}
                    </span>
                    <button
                        class="icon-btn small"
                        on:click=move |_| store.clear_terminal_shortcut()
                        title="Clear Terminal (⌘K)"
                        aria-label="clear terminal"
                    >
                        <img class="flaticon" src="/flaticon-delete.png" alt="" />
                    </button>
                    <button
                        class="icon-btn small"
                        on:click=move |_| store.toggle_terminal_maximized()
                        title=move || {
                            if store.terminal_maximized.get() {
                                "Restore Panel Size"
                            } else {
                                "Maximize Panel Size"
                            }
                        }
                        aria-label="toggle panel size"
                    >
                        <img
                            class="flaticon"
                            class:rotated=move || store.terminal_maximized.get()
                            src="/flaticon-up-arrow.png"
                            alt=""
                        />
                    </button>
                </div>
            </header>
            <div class="terminal-body">
                <div class="terminal-surface" node_ref=terminal_ref></div>
                {move || match store.shell_status.get() {
                    ShellStatus::Exited(code) => {
                        let detail = match code {
                            Some(code) => format!("Shell exited with code {code}"),
                            None => "Shell exited".into(),
                        };
                        Some(
                            view! {
                                <div class="terminal-overlay">
                                    <div class="overlay-card">
                                        <p>{detail}</p>
                                        <button class="btn primary" on:click=move |_| store.restart_shell()>
                                            "Restart Shell"
                                        </button>
                                    </div>
                                </div>
                            }
                            .into_any(),
                        )
                    }
                    ShellStatus::Failed(message) => Some(
                        view! {
                            <div class="terminal-overlay">
                                <div class="overlay-card">
                                    <p>"Terminal could not start"</p>
                                    <p class="overlay-detail">{message}</p>
                                    <button class="btn primary" on:click=move |_| store.restart_shell()>
                                        "Restart Shell"
                                    </button>
                                </div>
                            </div>
                        }
                        .into_any(),
                    ),
                    _ => None,
                }}
            </div>
        </section>
    }
}
