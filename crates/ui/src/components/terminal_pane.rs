use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::layout::{LayoutState, RegionId};
use crate::store::{AppStore, ShellStatus};
use crate::{bridge, tauri_api};

use super::region_header::RegionHeader;

#[component]
pub fn TerminalPane() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let layout = expect_context::<LayoutState>();
    let terminal_ref = NodeRef::<leptos::html::Div>::new();

    // The CLI agent running under the shell (opencode, mimocode, claude…),
    // polled from the pty's process tree.
    let agent = RwSignal::new(None::<String>);
    let interval = set_interval_with_handle(
        move || {
            if store.session_id.get_untracked().is_none() {
                agent.set(None);
                return;
            }
            spawn_local(async move {
                match tauri_api::terminal_agent().await {
                    Ok(detected) => agent.set(detected),
                    Err(_) => agent.set(None),
                }
            });
        },
        std::time::Duration::from_millis(1500),
    );
    on_cleanup(move || {
        if let Ok(interval) = interval {
            interval.clear();
        }
    });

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
        <section
            class="terminal-pane"
            class:full=move || store.terminal_full()
            style=move || {
                if store.terminal_full() {
                    String::new()
                } else {
                    format!("height: {}px", layout.panel_height())
                }
            }
        >
            <header class="panel-header">
                <div class="panel-tabs">
                    <RegionHeader region=RegionId::BottomPanel label="Terminal" class="panel-tab" />
                    {move || {
                        agent
                            .get()
                            .map(|name| {
                                view! {
                                    <span
                                        class="terminal-agent"
                                        title=format!("Running CLI agent: {name}")
                                    >
                                        <img
                                            class="flaticon terminal-agent-icon"
                                            src="/flaticon-agent-cli.png"
                                            alt=""
                                        />
                                        <span class="terminal-agent-name">{name.clone()}</span>
                                    </span>
                                }
                            })
                    }}
                </div>
                <div class="panel-actions">
                    <span
                        class="terminal-cli"
                        title=move || format!("Shell: {}", store.shell_name.get())
                    >
                        <img class="flaticon" src="/flaticon-terminal.png" alt="" />
                        <span class="terminal-cli-name">{move || store.shell_name.get()}</span>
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
