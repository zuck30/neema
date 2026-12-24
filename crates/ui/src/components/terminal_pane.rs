use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::layout::{LayoutState, RegionId};
use crate::store::{AppStore, ShellStatus, TerminalPane as TerminalPaneState};
use crate::{bridge, tauri_api};

use super::icons::{CloseIcon, HidePanelIcon, SplitTerminalIcon};
use super::region_header::RegionHeader;

#[component]
pub fn TerminalPane() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let layout = expect_context::<LayoutState>();

    // The CLI agent running under the focused split (opencode, mimocode,
    // claude…), polled from that pty's process tree.
    let agent = RwSignal::new(None::<String>);
    let interval = set_interval_with_handle(
        move || {
            let Some(session) = store
                .active_pane()
                .and_then(|pane| pane.session_id.get_untracked())
            else {
                agent.set(None);
                return;
            };
            spawn_local(async move {
                match tauri_api::terminal_agent(session).await {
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
                        on:click=move |_| store.split_terminal()
                        title="Split Terminal (⌘\\)"
                        aria-label="split terminal"
                    >
                        <SplitTerminalIcon />
                    </button>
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
                                "Maximize Panel Size (⌘J)"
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
                    <button
                        class="icon-btn small"
                        on:click=move |_| store.hide_terminal_panel(layout)
                        title="Hide Terminal (⌘⇧J)"
                        aria-label="hide terminal panel"
                    >
                        <HidePanelIcon />
                    </button>
                    <Show when=move || { store.pane_count() > 1 }>
                        <button
                            class="icon-btn small"
                            on:click=move |_| store.close_active_terminal()
                            title="Close Terminal"
                            aria-label="close terminal"
                        >
                            <CloseIcon />
                        </button>
                    </Show>
                </div>
            </header>
            <div class="terminal-body">
                <div class="terminal-splits">
                    <For each=move || store.terminals.get() key=|pane| pane.key let:pane>
                        <TerminalSplit pane=pane />
                    </For>
                </div>
            </div>
        </section>
    }
}

/// One xterm surface in the split row, with its own overlay and focus state.
#[component]
fn TerminalSplit(pane: TerminalPaneState) -> impl IntoView {
    let store = expect_context::<AppStore>();
    let terminal_ref = NodeRef::<leptos::html::Div>::new();

    Effect::new(move |_| {
        let Some(container) = terminal_ref.get() else {
            return;
        };
        if pane.ready.get_untracked() {
            // The panel moved or was hidden and shown again: move the live
            // xterm instance into the new container instead of losing it.
            bridge::attach_terminal(pane.key, &container);
            return;
        }
        let key = pane.key;
        let on_data = Closure::<dyn FnMut(String)>::new(move |data: String| {
            store.send_raw_input(key, data);
        });
        let on_resize = Closure::<dyn FnMut(u32, u32)>::new(move |cols: u32, rows: u32| {
            let cols = cols.clamp(1, u32::from(u16::MAX)) as u16;
            let rows = rows.clamp(1, u32::from(u16::MAX)) as u16;
            store.on_terminal_resize(key, cols, rows);
        });
        let on_alternate = Closure::<dyn FnMut(bool)>::new(move |alternate: bool| {
            store.on_alternate_screen(key, alternate);
        });
        let mounted = bridge::mount_terminal(
            key,
            &container,
            on_data.as_ref().unchecked_ref(),
            on_resize.as_ref().unchecked_ref(),
            on_alternate.as_ref().unchecked_ref(),
        );
        if mounted {
            on_data.forget();
            on_resize.forget();
            on_alternate.forget();
            pane.ready.set(true);
            store.on_terminal_ready(key);
        }
    });

    view! {
        <div
            class="terminal-split"
            class:active=move || store.active_terminal.get() == pane.key
            on:pointerdown=move |_| {
                if store.active_terminal.get_untracked() != pane.key {
                    store.set_active_terminal(pane.key);
                }
            }
        >
            <div class="terminal-surface" node_ref=terminal_ref></div>
            {move || match pane.status.get() {
                ShellStatus::Failed(message) => {
                    Some(
                        view! {
                            <div class="terminal-overlay">
                                <div class="overlay-card">
                                    <p>"Terminal could not start"</p>
                                    <p class="overlay-detail">{message}</p>
                                    <button
                                        class="btn primary"
                                        on:click=move |_| store.restart_shell(pane.key)
                                    >
                                        "Restart Shell"
                                    </button>
                                </div>
                            </div>
                        }
                            .into_any(),
                    )
                }
                _ => None,
            }}
        </div>
    }
}
