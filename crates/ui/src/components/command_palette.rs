use leptos::prelude::*;

use crate::layout::{LayoutState, RegionId, SettingsTab, ThemeTokens};
use crate::store::AppStore;

#[derive(Clone, Copy)]
enum PaletteAction {
    ToggleRegion(RegionId),
    SaveProfile,
    LoadProfile,
    ResetLayout,
    OpenSettings,
    ColorTheme,
    Theme(&'static str),
}

#[derive(Clone)]
struct PaletteCommand {
    label: String,
    action: PaletteAction,
}

fn palette_commands() -> Vec<PaletteCommand> {
    let mut commands = vec![
        PaletteCommand {
            label: "Preferences: Color Theme".into(),
            action: PaletteAction::ColorTheme,
        },
        PaletteCommand {
            label: "Open settings".into(),
            action: PaletteAction::OpenSettings,
        },
        PaletteCommand {
            label: "Reset layout".into(),
            action: PaletteAction::ResetLayout,
        },
        PaletteCommand {
            label: "Save layout profile…".into(),
            action: PaletteAction::SaveProfile,
        },
        PaletteCommand {
            label: "Load layout profile…".into(),
            action: PaletteAction::LoadProfile,
        },
    ];
    for region in RegionId::ALL {
        let label = if region == RegionId::BottomPanel {
            "Show/Hide Terminal Panel".to_owned()
        } else {
            format!("Show/Hide {}", region.label())
        };
        commands.push(PaletteCommand {
            label,
            action: PaletteAction::ToggleRegion(region),
        });
    }
    for name in ThemeTokens::builtin_names() {
        commands.push(PaletteCommand {
            label: format!("Switch theme: {name}"),
            action: PaletteAction::Theme(name),
        });
    }
    commands
}

fn execute_action(layout: LayoutState, action: PaletteAction) {
    layout.close_palette();
    match action {
        PaletteAction::ToggleRegion(region) => layout.toggle_region(region),
        PaletteAction::ResetLayout => layout.reset_layout_only(),
        PaletteAction::OpenSettings => {
            layout.open_settings(SettingsTab::Appearance);
        }
        PaletteAction::ColorTheme => layout.open_theme_picker(),
        PaletteAction::Theme(name) => layout.set_theme_name(name),
        PaletteAction::SaveProfile => {
            if let Some(window) = web_sys::window() {
                match window.prompt_with_message("Profile name") {
                    Ok(Some(name)) if !name.trim().is_empty() => {
                        if let Err(error) = layout.save_profile(&name) {
                            layout.announce(error);
                        }
                    }
                    Ok(_) => {}
                    Err(_) => layout.announce("Could not open profile prompt"),
                }
            }
        }
        PaletteAction::LoadProfile => {
            if let Some(window) = web_sys::window() {
                let hint = format!("Profile to load ({})", layout.list_profiles().join(", "));
                match window.prompt_with_message(&hint) {
                    Ok(Some(name)) if !name.trim().is_empty() => {
                        if let Err(error) = layout.load_profile(name.trim()) {
                            layout.announce(error);
                        }
                    }
                    Ok(_) => {}
                    Err(_) => layout.announce("Could not open profile prompt"),
                }
            }
        }
    }
}

#[component]
pub fn CommandPalette() -> impl IntoView {
    let layout = expect_context::<LayoutState>();
    let _store = expect_context::<AppStore>();
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let query = RwSignal::new(String::new());
    let selected = RwSignal::new(0_usize);

    Effect::new(move |_| {
        if layout.palette_open.get() {
            query.set(String::new());
            selected.set(0);
            if let Some(input) = input_ref.get() {
                let _ = input.focus();
            }
        }
    });

    let filtered = move || {
        let needle = query.get().to_lowercase();
        palette_commands()
            .into_iter()
            .filter(|command| needle.is_empty() || command.label.to_lowercase().contains(&needle))
            .collect::<Vec<_>>()
    };

    view! {
        <Show when=move || layout.palette_open.get()>
            <div class="palette-overlay">
                <button
                    type="button"
                    class="palette-backdrop"
                    aria-label="close command palette"
                    on:click=move |_| layout.close_palette()
                ></button>
                <div
                    class="palette-dialog"
                    role="dialog"
                    aria-modal="true"
                    aria-label="Command palette"
                >
                    <input
                        node_ref=input_ref
                        class="palette-input"
                        type="text"
                        role="combobox"
                        aria-expanded="true"
                        aria-controls="command-palette-list"
                        aria-label="Search commands"
                        placeholder="Type a command…"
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
                                let len = filtered().len();
                                if len > 0 {
                                    selected.update(|index| *index = (*index + 1) % len);
                                }
                            }
                            "ArrowUp" => {
                                event.prevent_default();
                                let len = filtered().len();
                                if len > 0 {
                                    selected.update(|index| *index = (*index + len - 1) % len);
                                }
                            }
                            "Enter" => {
                                event.prevent_default();
                                event.stop_propagation();
                                let items = filtered();
                                if !items.is_empty() {
                                    let index = selected.get_untracked().min(items.len() - 1);
                                    execute_action(layout, items[index].action);
                                }
                            }
                            "Escape" => {
                                event.prevent_default();
                                event.stop_propagation();
                                layout.close_palette();
                            }
                            _ => {}
                        }
                    />
                    <div class="palette-list" id="command-palette-list" role="listbox">
                        {move || {
                            let items = filtered();
                            if items.is_empty() {
                                return view! {
                                    <div class="palette-empty">"No matching commands"</div>
                                }
                                .into_any();
                            }
                            let current = selected.get().min(items.len() - 1);
                            items
                                .into_iter()
                                .enumerate()
                                .map(|(index, command)| {
                                    let action = command.action;
                                    view! {
                                        <button
                                            type="button"
                                            class="palette-item"
                                            class:selected=index == current
                                            role="option"
                                            aria-selected=if index == current { "true" } else { "false" }
                                            on:click=move |_| execute_action(layout, action)
                                        >
                                            {command.label}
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
