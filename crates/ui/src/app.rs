use leptos::ev;
use leptos::prelude::*;

use crate::components::activity_bar::ActivityBar;
use crate::components::cheatsheet::Cheatsheet;
use crate::components::command_palette::CommandPalette;
use crate::components::editor_pane::EditorPane;
use crate::components::file_finder::FileFinder;
use crate::components::file_tree::FileTree;
use crate::components::floating_window::FloatingLayer;
use crate::components::resize_handle::{HorizontalHandle, VerticalHandle};
use crate::components::search_panel::SearchPanel;
use crate::components::settings_panel::SettingsPanel;
use crate::components::status_bar::StatusBar;
use crate::components::terminal_pane::TerminalPane;
use crate::components::terminal_picker::TerminalPicker;
use crate::components::theme_picker::ThemePicker;
use crate::components::title_bar::TitleBar;
use crate::components::toast::ToastView;
use crate::components::update_banner::UpdateBanner;
use crate::components::wallpaper::WallpaperLayer;
use crate::components::welcome::WelcomeScreen;
use crate::layout::{DockSide, DropTarget, LayoutState, RegionId, SettingsTab, FLOATING_MOVE_STEP};
use crate::store::{AppStore, SidebarView};
use crate::ui_state::WorkbenchUiState;
use crate::updater::UpdateState;

fn maximized_class(region: RegionId) -> &'static str {
    match region {
        RegionId::TitleBar => "max-title-bar",
        RegionId::ActivityBar => "max-activity-bar",
        RegionId::Explorer => "max-explorer",
        RegionId::Editor => "max-editor",
        RegionId::BottomPanel => "max-bottom-panel",
        RegionId::StatusBar => "max-status-bar",
    }
}

#[component]
pub fn App() -> impl IntoView {
    let store = AppStore::new();
    let layout = LayoutState::new();
    let ui = WorkbenchUiState::new();
    let update = UpdateState::new();
    provide_context(store);
    provide_context(layout);
    provide_context(ui);
    provide_context(update);
    layout.install_persistence();
    layout.start_wallpaper();
    store.start();
    update.start_check();
    Effect::new(move |_| {
        if !layout.visible(RegionId::BottomPanel) {
            if store.terminal_maximized.get_untracked() {
                store.terminal_maximized.set(false);
            }
            if store.alternate_screen.get_untracked() && !store.editor_revealed.get_untracked() {
                store.editor_revealed.set(true);
            }
        }
    });

    let key_listener = window_event_listener(ev::keydown, move |event| {
        handle_shortcut(store, layout, ui, &event);
    });
    let resize_listener = window_event_listener(ev::resize, move |_| {
        layout.reclamp_for_viewport();
    });
    on_cleanup(move || {
        key_listener.remove();
        resize_listener.remove();
    });

    let workbench_class = move || {
        let current = layout.layout.get();
        let mut classes = vec!["workbench".to_owned()];
        if current.dock(RegionId::Explorer) == DockSide::Right {
            classes.push("explorer-right".into());
        }
        if current.dock(RegionId::ActivityBar) == DockSide::Right {
            classes.push("activity-right".into());
        }
        if let Some(region) = layout.maximized_region.get() {
            classes.push(maximized_class(region).into());
        }
        classes.join(" ")
    };

    let bottom_side_left = move || {
        let config = layout
            .layout
            .with(|layout| layout.region(RegionId::BottomPanel));
        config.visible && !config.floating && config.dock == DockSide::Left
    };
    let bottom_side_right = move || {
        let config = layout
            .layout
            .with(|layout| layout.region(RegionId::BottomPanel));
        config.visible && !config.floating && config.dock == DockSide::Right
    };
    let bottom_main = move || {
        let config = layout
            .layout
            .with(|layout| layout.region(RegionId::BottomPanel));
        config.visible
            && !config.floating
            && !matches!(config.dock, DockSide::Left | DockSide::Right)
    };
    let editor_in_main = move || {
        store.editor_visible()
            && layout.visible(RegionId::Editor)
            && !layout.floating(RegionId::Editor)
    };
    let resize_handle_visible = move || {
        editor_in_main()
            && bottom_main()
            && !layout
                .maximized_region
                .get()
                .is_some_and(|region| region == RegionId::BottomPanel)
            && !store.terminal_maximized.get()
    };

    view! {
        <div class="app-root">
            <WallpaperLayer />
            <div class="app-shell">
                <Show when=move || {
                    layout.visible(RegionId::TitleBar) && !layout.floating(RegionId::TitleBar)
                }>
                    <TitleBar />
                </Show>

                <div class=workbench_class>
                    <Show when=move || {
                        layout.visible(RegionId::ActivityBar)
                            && !layout.floating(RegionId::ActivityBar)
                    }>
                        <ActivityBar />
                    </Show>

                    <Show when=move || {
                        layout.visible(RegionId::Explorer)
                            && !layout.floating(RegionId::Explorer)
                    }>
                        {move || match store.sidebar_view.get() {
                            SidebarView::Explorer => view! { <FileTree /> }.into_any(),
                            SidebarView::Search => view! { <SearchPanel /> }.into_any(),
                        }}
                    </Show>
                    <Show when=move || {
                        layout.visible(RegionId::Explorer)
                            && !layout.floating(RegionId::Explorer)
                    }>
                        <VerticalHandle />
                    </Show>

                    <Show when=bottom_side_left>
                        <div
                            class="terminal-side left"
                            style=move || format!("width: {}px", layout.panel_height())
                        >
                            <TerminalPane />
                        </div>
                    </Show>

                    <main class="main-area">
                        <Show
                            when=move || store.folder.get().is_some()
                            fallback=move || view! { <WelcomeScreen /> }
                        >
                            <div class="workspace-column">
                                <Show when=move || editor_in_main()>
                                    <EditorPane />
                                </Show>
                                <Show when=move || resize_handle_visible()>
                                    <HorizontalHandle />
                                </Show>
                                <Show when=move || bottom_main()>
                                    <TerminalPane />
                                </Show>
                                <Show when=move || !layout.visible(RegionId::BottomPanel)>
                                    <button
                                        type="button"
                                        class="terminal-collapsed-bar"
                                        title="Show Terminal (⌘⇧J)"
                                        on:click=move |_| {
                                            store.show_terminal_panel(layout);
                                            store.focus_terminal_shortcut();
                                        }
                                    >
                                        <img
                                            class="flaticon"
                                            src="/flaticon-terminal.png"
                                            alt=""
                                        />
                                        <span>"Terminal"</span>
                                        <span class="terminal-collapsed-hint">
                                            "Show ⌘⇧J"
                                        </span>
                                    </button>
                                </Show>
                            </div>
                        </Show>
                    </main>

                    <Show when=bottom_side_right>
                        <div
                            class="terminal-side right"
                            style=move || format!("width: {}px", layout.panel_height())
                        >
                            <TerminalPane />
                        </div>
                    </Show>
                </div>

                <Show when=move || {
                    layout.visible(RegionId::StatusBar) && !layout.floating(RegionId::StatusBar)
                }>
                    <StatusBar />
                </Show>

                <FloatingLayer />
                <SettingsPanel />
                <CommandPalette />
                <ThemePicker />
                <FileFinder open=ui.file_finder_open />
                <Cheatsheet open=ui.cheatsheet_open />
                <TerminalPicker open=ui.terminal_picker_open />

                {move || {
                    layout.drag.get().map(|state| {
                        let target = state.target;
                        view! {
                            <div class="region-drop-layer" aria-hidden="true">
                                <div
                                    class="drop-zone drop-left"
                                    class:active=target == Some(DropTarget::Left)
                                >
                                    "Left"
                                </div>
                                <div
                                    class="drop-zone drop-right"
                                    class:active=target == Some(DropTarget::Right)
                                >
                                    "Right"
                                </div>
                                <div
                                    class="drop-zone drop-bottom"
                                    class:active=target == Some(DropTarget::Bottom)
                                >
                                    "Bottom"
                                </div>
                                <div
                                    class="drop-zone drop-float"
                                    class:active=target == Some(DropTarget::Float)
                                >
                                    "Float"
                                </div>
                                <div
                                    class="region-ghost"
                                    style=format!(
                                        "left: {}px; top: {}px; width: {}px; height: {}px;",
                                        state.ghost_x,
                                        state.ghost_y,
                                        state.ghost_width,
                                        state.ghost_height
                                    )
                                >
                                    {state.region.label()}
                                </div>
                            </div>
                        }
                    })
                }}

                <div class="sr-only" aria-live="polite" aria-atomic="true">
                    {move || layout.announcement.get()}
                </div>

                <ToastView />
                <UpdateBanner />

                {move || {
                    store
                        .busy
                        .get()
                        .then(|| view! { <div class="busy-strip" aria-hidden="true"></div> })
                }}

                {move || {
                    store.drag_active.get().then(|| {
                        view! {
                            <div class="drop-overlay">
                                <div class="drop-card">"Drop a folder to open"</div>
                            </div>
                        }
                    })
                }}
            </div>
        </div>
    }
}

/// Whether keyboard focus is inside the terminal pane.
fn terminal_focused() -> bool {
    web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.active_element())
        .is_some_and(|element| element.closest(".terminal-pane").ok().flatten().is_some())
}

fn active_floating_region(layout: LayoutState) -> Option<RegionId> {
    if let Some(region) = layout.active_floating.get_untracked() {
        if layout.visible(region) && layout.floating(region) {
            return Some(region);
        }
    }
    layout.layout.with_untracked(|current| {
        RegionId::ALL.into_iter().find(|region| {
            let config = current.region(*region);
            config.visible && config.floating
        })
    })
}

fn handle_shortcut(
    store: AppStore,
    layout: LayoutState,
    ui: WorkbenchUiState,
    event: &web_sys::KeyboardEvent,
) {
    let key = event.key().to_lowercase();
    if key == "escape" {
        if store.recent_menu_open.get_untracked() {
            event.prevent_default();
            store.recent_menu_open.set(false);
            return;
        }
        if ui.any_open() {
            event.prevent_default();
            ui.close_all();
            return;
        }
        if layout.drag.get_untracked().is_some() {
            event.prevent_default();
            layout.cancel_region_drag();
            return;
        }
        if layout.theme_picker_open.get_untracked() {
            event.prevent_default();
            layout.cancel_theme_picker();
            return;
        }
        if layout.palette_open.get_untracked() {
            event.prevent_default();
            layout.close_palette();
            return;
        }
        if layout.settings_open.get_untracked() {
            event.prevent_default();
            layout.cancel_settings();
            return;
        }
        if store.editor.find.open.get_untracked() {
            event.prevent_default();
            store.close_find();
            return;
        }
        if let Some(region) = active_floating_region(layout) {
            event.prevent_default();
            layout.close_floating(region);
            return;
        }
        if layout.maximized_region.get_untracked().is_some() {
            event.prevent_default();
            layout.maximized_region.set(None);
        }
        return;
    }
    if !event.meta_key() || event.ctrl_key() {
        return;
    }
    let shift = event.shift_key();
    let code = event.code();

    // Find and replace inside the active editor file (⌘F / ⌘⌥F), and search
    // across the whole folder (⌘⇧F).
    if code == "KeyF" {
        let blocked = terminal_focused()
            || layout.settings_open.get_untracked()
            || layout.palette_open.get_untracked()
            || layout.theme_picker_open.get_untracked();
        if !blocked {
            if shift {
                event.prevent_default();
                if !event.repeat() {
                    store.show_search();
                    if !layout.visible(RegionId::Explorer) {
                        layout.toggle_region(RegionId::Explorer);
                    }
                }
            } else if store.can_find_in_editor() {
                event.prevent_default();
                if !event.repeat() {
                    store.open_find(event.alt_key());
                }
            }
        }
        return;
    }

    if event.alt_key() {
        return;
    }

    let zoom_in = code == "Equal" || code == "NumpadAdd" || key == "=" || key == "+";
    let zoom_out = code == "Minus" || code == "NumpadSubtract" || key == "-" || key == "_";
    let zoom_reset = code == "Digit0" || code == "Numpad0" || key == "0";
    if zoom_in || zoom_out || zoom_reset {
        event.prevent_default();
        if zoom_in {
            crate::bridge::zoom_in();
        } else if zoom_out {
            crate::bridge::zoom_out();
        } else {
            crate::bridge::zoom_reset();
        }
        return;
    }

    if key == "," {
        event.prevent_default();
        if !event.repeat() {
            layout.open_settings(SettingsTab::Appearance);
        }
        return;
    }

    if key == "p" {
        event.prevent_default();
        if !event.repeat() {
            ui.close_all();
            if shift {
                layout.toggle_palette();
            } else if store.folder.get_untracked().is_some() {
                ui.file_finder_open.set(true);
            } else {
                store.pick_folder_flow();
            }
        }
        return;
    }

    if key == "/" && !shift {
        event.prevent_default();
        if !event.repeat() {
            let show = !ui.cheatsheet_open.get_untracked();
            ui.close_all();
            ui.cheatsheet_open.set(show);
        }
        return;
    }

    if key == "o" {
        event.prevent_default();
        if !event.repeat() {
            if shift {
                store.reopen_last_folder();
            } else {
                store.pick_folder_flow();
            }
        }
        return;
    }

    if code == "Backquote" || key == "`" {
        event.prevent_default();
        if !event.repeat() {
            store.show_terminal_panel(layout);
            store.focus_terminal_shortcut();
        }
        return;
    }

    // ⌘\ opens another terminal split, like VS Code.
    if code == "Backslash" || key == "\\" {
        event.prevent_default();
        if !event.repeat() && store.folder.get_untracked().is_some() {
            store.show_terminal_panel(layout);
            store.split_terminal();
        }
        return;
    }

    if store.alternate_screen.get_untracked() {
        return;
    }

    if key == "v" && shift {
        // Keep paste-and-match-style working in the terminal; only toggle the
        // preview when the terminal does not own the focus.
        if !terminal_focused() && store.active_tab_is_markdown() {
            event.prevent_default();
            if !event.repeat() {
                store.toggle_preview();
            }
        }
        return;
    }

    if key == "k" && !shift {
        event.prevent_default();
        if !event.repeat() {
            store.clear_terminal_shortcut();
        }
    } else if key == "s" {
        if shift {
            event.prevent_default();
            if !event.repeat() {
                layout.toggle_region(RegionId::StatusBar);
            }
        } else if store.editor.active_is_dirty() {
            event.prevent_default();
            if !event.repeat() {
                store.save_file();
            }
        }
    } else if key == "b" {
        event.prevent_default();
        if !event.repeat() {
            if shift {
                layout.toggle_region(RegionId::ActivityBar);
            } else {
                layout.toggle_region(RegionId::Explorer);
            }
        }
    } else if code == "KeyJ" {
        event.prevent_default();
        if !event.repeat() {
            if shift {
                store.toggle_terminal_panel(layout);
            } else if layout.visible(RegionId::BottomPanel) {
                store.toggle_terminal_maximized();
            } else {
                store.show_terminal_panel(layout);
            }
        }
    } else if key == "t" && shift {
        event.prevent_default();
        if !event.repeat() {
            layout.toggle_region(RegionId::TitleBar);
        }
    } else if key == "d" && shift {
        if let Some(region) = active_floating_region(layout) {
            event.prevent_default();
            if !event.repeat() {
                layout.re_dock_region(region);
            }
        }
    } else if shift
        && matches!(
            code.as_str(),
            "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown"
        )
    {
        if let Some(region) = active_floating_region(layout) {
            event.prevent_default();
            if event.repeat() {
                // Keyboard repeats are allowed for continuous movement.
            }
            match code.as_str() {
                "ArrowLeft" => {
                    layout.move_floating_step(region, -FLOATING_MOVE_STEP, 0.0);
                }
                "ArrowRight" => {
                    layout.move_floating_step(region, FLOATING_MOVE_STEP, 0.0);
                }
                "ArrowUp" => {
                    layout.resize_floating_step(region, 0.0, FLOATING_MOVE_STEP);
                }
                "ArrowDown" => {
                    layout.resize_floating_step(region, 0.0, -FLOATING_MOVE_STEP);
                }
                _ => {}
            }
        }
    }
}
