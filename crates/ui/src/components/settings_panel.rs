use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::fonts::CODING_FONTS;
use crate::layout::{
    list_profiles_with, Density, DockSide, FileIconStyle, LayoutState, RegionConfig, RegionId,
    SettingsTab, ThemeTokens, WallpaperFit, MAX_CORNER_RADIUS, MAX_FONT_SIZE, MAX_ICON_SIZE,
    MAX_UI_SCALE, MAX_WALLPAPER_BLUR, MAX_WALLPAPER_DIM, MAX_WALLPAPER_PANEL_OPACITY,
    MIN_FONT_SIZE, MIN_ICON_SIZE, MIN_UI_SCALE, MIN_WALLPAPER_PANEL_OPACITY,
};
use crate::shortcuts::SHORTCUTS;

use super::wallpaper::wallpaper_url;

const THEME_COLORS: &[(&str, &str)] = &[
    ("surfaces.bg", "Background"),
    ("surfaces.bg_elevated", "Elevated surface"),
    ("surfaces.bg_overlay", "Overlay surface"),
    ("surfaces.bg_hover", "Hover surface"),
    ("surfaces.bg_active", "Active surface"),
    ("surfaces.bg_input", "Input surface"),
    ("borders.border", "Border"),
    ("borders.border_strong", "Strong border"),
    ("borders.focus_ring", "Focus ring"),
    ("text.text", "Text"),
    ("text.text_muted", "Muted text"),
    ("text.text_disabled", "Disabled text"),
    ("text.text_inverse", "Inverse text"),
    ("accent.accent", "Accent"),
    ("accent.accent_hover", "Accent hover"),
    ("accent.accent_soft", "Accent soft"),
    ("semantic.success", "Success"),
    ("semantic.warning", "Warning"),
    ("semantic.error", "Error"),
    ("semantic.info", "Info"),
    ("semantic.dirty", "Dirty"),
    ("semantic.modified", "Modified"),
    ("terminal.term_bg", "Terminal background"),
    ("terminal.term_fg", "Terminal foreground"),
    ("terminal.term_cursor", "Terminal cursor"),
    ("terminal.term_selection", "Terminal selection"),
    ("terminal.ansi.black", "ANSI black"),
    ("terminal.ansi.red", "ANSI red"),
    ("terminal.ansi.green", "ANSI green"),
    ("terminal.ansi.yellow", "ANSI yellow"),
    ("terminal.ansi.blue", "ANSI blue"),
    ("terminal.ansi.magenta", "ANSI magenta"),
    ("terminal.ansi.cyan", "ANSI cyan"),
    ("terminal.ansi.white", "ANSI white"),
    ("terminal.ansi.bright_black", "ANSI bright black"),
    ("terminal.ansi.bright_red", "ANSI bright red"),
    ("terminal.ansi.bright_green", "ANSI bright green"),
    ("terminal.ansi.bright_yellow", "ANSI bright yellow"),
    ("terminal.ansi.bright_blue", "ANSI bright blue"),
    ("terminal.ansi.bright_magenta", "ANSI bright magenta"),
    ("terminal.ansi.bright_cyan", "ANSI bright cyan"),
    ("terminal.ansi.bright_white", "ANSI bright white"),
    ("syntax.keyword", "Syntax keyword"),
    ("syntax.string", "Syntax string"),
    ("syntax.number", "Syntax number"),
    ("syntax.comment", "Syntax comment"),
    ("syntax.function", "Syntax function"),
    ("syntax.type", "Syntax type"),
    ("syntax.operator", "Syntax operator"),
    ("syntax.punctuation", "Syntax punctuation"),
];

fn theme_color_get(tokens: &ThemeTokens, key: &str) -> String {
    let pointer = format!("/{}", key.replace('.', "/"));
    serde_json::to_value(tokens)
        .ok()
        .and_then(|value| {
            value
                .pointer(&pointer)
                .and_then(|v| v.as_str())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| "#000000".into())
}

fn theme_color_set(tokens: &mut ThemeTokens, key: &str, value: String) {
    let pointer = format!("/{}", key.replace('.', "/"));
    let Ok(mut json) = serde_json::to_value(&*tokens) else {
        return;
    };
    let Some(slot) = json.pointer_mut(&pointer) else {
        return;
    };
    if let serde_json::Value::String(current) = slot {
        *current = value;
    }
    if let Ok(next) = serde_json::from_value::<ThemeTokens>(json) {
        *tokens = next;
    }
}

fn copy_text(text: String) {
    if let Some(window) = web_sys::window() {
        let clipboard = window.navigator().clipboard();
        spawn_local(async move {
            let _ = wasm_bindgen_futures::JsFuture::from(clipboard.write_text(&text)).await;
        });
    }
}

fn parse_number(value: &str) -> Option<f64> {
    value
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
}

/// Options for every font bundled from the coding-fonts collection.
fn coding_font_options() -> AnyView {
    view! {
        <optgroup label="Coding fonts">
            {CODING_FONTS
                .iter()
                .map(|name| view! { <option value=*name>{*name}</option> })
                .collect_view()}
        </optgroup>
    }
    .into_any()
}

/// Which select option matches a stored mono font stack.
fn mono_font_choice(stack: &str) -> String {
    if stack == "Oxanium" || stack == "monospace" {
        return stack.to_owned();
    }
    if let Some(name) = CODING_FONTS
        .iter()
        .find(|name| stack.starts_with(&format!("\"{name}\"")))
    {
        return (*name).to_owned();
    }
    "system".to_owned()
}

fn tab_flaticon(tab: SettingsTab) -> &'static str {
    match tab {
        SettingsTab::Appearance => "/flaticon-appearance.png",
        SettingsTab::Layout => "/flaticon-layout.png",
        SettingsTab::Regions => "/flaticon-regions.png",
        SettingsTab::Profiles => "/flaticon-profile.png",
        SettingsTab::Shortcuts => "/flaticon-shortcut.png",
        SettingsTab::Advanced => "/flaticon-advanced.png",
    }
}

fn tab_description(tab: SettingsTab) -> &'static str {
    match tab {
        SettingsTab::Appearance => "Themes, fonts, wallpaper and theme colors.",
        SettingsTab::Layout => "Sidebar and bottom panel sizes.",
        SettingsTab::Regions => "Show, dock, float and size workbench regions.",
        SettingsTab::Profiles => "Save, load and transfer named layout profiles.",
        SettingsTab::Shortcuts => "Keyboard shortcuts available in the workbench.",
        SettingsTab::Advanced => "Reset the workbench or export the full configuration.",
    }
}

fn update_token_color(layout: LayoutState, key: String, value: String) {
    layout.layout.update(|current| {
        let mut theme = current.theme.clone();
        theme_color_set(&mut theme, &key, value);
        current.theme = theme;
        current.theme_name = "Custom".into();
    });
}

fn number_input(
    value: impl Fn() -> String + Send + Sync + 'static,
    on_input: impl Fn(f64) + 'static,
    min: f64,
    max: f64,
    step: f64,
    label: &'static str,
) -> AnyView {
    view! {
        <label class="setting-row">
            <span class="setting-label">{label}</span>
            <input
                class="setting-input"
                type="number"
                min=min
                max=max
                step=step
                prop:value=value
                on:input=move |event| {
                    if let Some(parsed) = parse_number(&event_target_value(&event)) {
                        on_input(parsed);
                    }
                }
            />
        </label>
    }
    .into_any()
}

fn slider_input(
    value: impl Fn() -> String + Send + Sync + 'static,
    display: impl Fn() -> String + Send + Sync + 'static,
    on_input: impl Fn(f64) + 'static,
    min: f64,
    max: f64,
    step: f64,
    label: &'static str,
) -> AnyView {
    view! {
        <label class="setting-row">
            <span class="setting-label">{label}</span>
            <div class="setting-slider">
                <input
                    type="range"
                    min=min
                    max=max
                    step=step
                    prop:value=value
                    on:input=move |event| {
                        if let Some(parsed) = parse_number(&event_target_value(&event)) {
                            on_input(parsed);
                        }
                    }
                />
                <span class="setting-value">{display}</span>
            </div>
        </label>
    }
    .into_any()
}

#[component]
fn RegionSettingsRow(layout: LayoutState, region: RegionId) -> impl IntoView {
    let config = move || layout.layout.with(|current| current.region(region));
    let label = region.label();
    view! {
        <div class="region-setting-card">
            <div class="region-setting-head">
                <strong>{label}</strong>
                <label class="setting-check">
                    <input
                        type="checkbox"
                        prop:checked=move || config().visible
                        on:change=move |event| {
                            layout.set_region_visible(region, event_target_checked(&event));
                        }
                    />
                    <span>"Visible"</span>
                </label>
                <label class="setting-check">
                    <input
                        type="checkbox"
                        prop:checked=move || config().floating
                        on:change=move |event| {
                            if event_target_checked(&event) {
                                layout.float_region(region);
                            } else {
                                layout.re_dock_region(region);
                            }
                        }
                    />
                    <span>"Float"</span>
                </label>
                <label class="setting-row inline">
                    <span class="setting-label">"Dock"</span>
                    <select
                        class="setting-input"
                        prop:value=move || {
                            match config().dock {
                                DockSide::Left => "left",
                                DockSide::Right => "right",
                                DockSide::Bottom => "bottom",
                                DockSide::Float => "float",
                            }
                        }
                        on:change=move |event| {
                            let side = match event_target_value(&event).as_str() {
                                "right" => DockSide::Right,
                                "bottom" => DockSide::Bottom,
                                "float" => DockSide::Float,
                                _ => DockSide::Left,
                            };
                            layout.set_region_dock(region, side);
                        }
                    >
                        <option value="left">"Left"</option>
                        <option value="right">"Right"</option>
                        <option value="bottom">"Bottom"</option>
                        <option value="float">"Float"</option>
                    </select>
                </label>
            </div>
            <div class="region-setting-sizes">
                {number_input(
                    move || format!("{:.0}", config().min_size.width),
                    move |value| layout.update_region_config(region, |config| {
                        config.min_size.width = value.max(1.0);
                    }),
                    40.0,
                    1200.0,
                    4.0,
                    "Min width",
                )}
                {number_input(
                    move || format!("{:.0}", config().min_size.height),
                    move |value| layout.update_region_config(region, |config| {
                        config.min_size.height = value.max(1.0);
                    }),
                    40.0,
                    1200.0,
                    4.0,
                    "Min height",
                )}
                {number_input(
                    move || {
                        config()
                            .max_size
                            .map(|size| format!("{:.0}", size.width))
                            .unwrap_or_default()
                    },
                    move |value| layout.update_region_config(region, |config| {
                        let mut size = config
                            .max_size
                            .unwrap_or(RegionConfig::default_for(region).min_size);
                        size.width = value.max(config.min_size.width);
                        config.max_size = Some(size);
                    }),
                    40.0,
                    4000.0,
                    4.0,
                    "Max width",
                )}
                {number_input(
                    move || {
                        config()
                            .max_size
                            .map(|size| format!("{:.0}", size.height))
                            .unwrap_or_default()
                    },
                    move |value| layout.update_region_config(region, |config| {
                        let mut size = config
                            .max_size
                            .unwrap_or(RegionConfig::default_for(region).min_size);
                        size.height = value.max(config.min_size.height);
                        config.max_size = Some(size);
                    }),
                    40.0,
                    4000.0,
                    4.0,
                    "Max height",
                )}
            </div>
        </div>
    }
}

#[component]
pub fn SettingsPanel() -> impl IntoView {
    let layout = expect_context::<LayoutState>();
    let dialog_ref = NodeRef::<leptos::html::Div>::new();

    let theme_import = RwSignal::new(String::new());
    let theme_error = RwSignal::new(None::<String>);
    let profile_name = RwSignal::new(String::new());
    let profile_export = RwSignal::new(String::new());
    let profile_import = RwSignal::new(String::new());
    let profile_error = RwSignal::new(None::<String>);
    let advanced_export = RwSignal::new(String::new());
    let advanced_error = RwSignal::new(None::<String>);
    let wallpaper_error = RwSignal::new(None::<String>);
    let wallpaper_picking = RwSignal::new(false);
    let settings_query = RwSignal::new(String::new());

    let on_dialog_keydown = move |event: web_sys::KeyboardEvent| {
        if event.key() == "Escape" {
            event.prevent_default();
            event.stop_propagation();
            layout.cancel_settings();
            return;
        }
        if event.key() != "Tab" {
            return;
        }
        let Some(dialog) = dialog_ref.get() else {
            return;
        };
        let Ok(nodes) = dialog.query_selector_all(
            "button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex]:not([tabindex='-1'])",
        ) else {
            return;
        };
        let count = nodes.length();
        if count == 0 {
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
        <Show when=move || layout.settings_open.get()>
            <div class="settings-overlay">
                <button
                    type="button"
                    class="settings-backdrop"
                    aria-label="close settings"
                    on:click=move |_| layout.cancel_settings()
                ></button>
                <div
                    node_ref=dialog_ref
                    class="settings-dialog"
                    role="dialog"
                    aria-modal="true"
                    aria-label="Workbench settings"
                    on:keydown=on_dialog_keydown
                >
                    <header class="settings-topbar">
                        <div class="settings-topbar-title">
                            <img
                                class="flaticon settings-topbar-icon"
                                src="/flaticon-preferences.png"
                                alt=""
                            />
                            <span class="settings-topbar-name">"Settings"</span>
                        </div>
                        <label class="settings-search">
                            <img class="flaticon" src="/flaticon-search.png" alt="" />
                            <input
                                type="search"
                                placeholder="Search settings"
                                aria-label="Search settings"
                                prop:value=move || settings_query.get()
                                on:input=move |event| settings_query.set(event_target_value(&event))
                            />
                        </label>
                        <button
                            type="button"
                            class="icon-btn settings-close"
                            aria-label="close settings"
                            title="Close (Esc)"
                            on:click=move |_| layout.cancel_settings()
                        >
                            "×"
                        </button>
                    </header>
                    <div class="settings-layout">
                        <aside class="settings-sidebar">
                            <nav
                                class="settings-tabs"
                                role="tablist"
                                aria-label="Settings sections"
                                aria-orientation="vertical"
                            >
                                {move || {
                                    let query = settings_query.get().trim().to_lowercase();
                                    let tabs: Vec<SettingsTab> = SettingsTab::ALL
                                        .into_iter()
                                        .filter(|tab| {
                                            query.is_empty()
                                                || tab.label().to_lowercase().contains(&query)
                                                || tab_description(*tab).to_lowercase().contains(&query)
                                        })
                                        .collect();
                                    if tabs.is_empty() {
                                        return view! {
                                            <div class="settings-nav-empty">"No matching settings"</div>
                                        }
                                            .into_any();
                                    }
                                    tabs.into_iter()
                                        .map(|tab| {
                                            view! {
                                                <button
                                                    type="button"
                                                    role="tab"
                                                    class="settings-tab"
                                                    class:active=move || layout.settings_tab.get() == tab
                                                    aria-selected=move || {
                                                        if layout.settings_tab.get() == tab { "true" } else { "false" }
                                                    }
                                                    on:click=move |_| layout.settings_tab.set(tab)
                                                >
                                                    <img
                                                        class="flaticon settings-tab-icon"
                                                        src=tab_flaticon(tab)
                                                        alt=""
                                                    />
                                                    <span class="settings-tab-label">{tab.label()}</span>
                                                </button>
                                            }
                                        })
                                        .collect_view()
                                        .into_any()
                                }}
                            </nav>
                        </aside>
                        <section class="settings-main">
                            <div class="settings-page-head">
                                <h2 class="settings-title">
                                    {move || layout.settings_tab.get().label()}
                                </h2>
                                <p class="settings-subtitle">
                                    {move || tab_description(layout.settings_tab.get())}
                                </p>
                            </div>
                            <div class="settings-body">
                        <Show when=move || layout.settings_tab.get() == SettingsTab::Appearance>
                            <div class="settings-section">
                                <h3 class="settings-section-title">"Color Theme"</h3>
                                <label class="setting-row">
                                    <span class="setting-label">"Color theme"</span>
                                    <select
                                        class="setting-input"
                                        prop:value=move || {
                                            layout.layout.with(|current| current.theme_name.clone())
                                        }
                                        on:change=move |event| {
                                            layout.set_theme_name(&event_target_value(&event));
                                        }
                                    >
                                        {ThemeTokens::builtin_names()
                                            .into_iter()
                                            .map(|name| view! { <option value=name>{name}</option> })
                                            .collect_view()}
                                    </select>
                                </label>
                                <label class="setting-row">
                                    <span class="setting-label">"Theme JSON import"</span>
                                    <textarea
                                        class="setting-input setting-textarea"
                                        rows="2"
                                        placeholder="Paste a versioned theme JSON"
                                        prop:value=move || theme_import.get()
                                        on:input=move |event| theme_import.set(event_target_value(&event))
                                    ></textarea>
                                </label>
                                <div class="settings-button-row">
                                    <button
                                        type="button"
                                        class="btn subtle small"
                                        on:click=move |_| {
                                            match layout.import_theme(&theme_import.get_untracked()) {
                                                Ok(name) => {
                                                    theme_error.set(None);
                                                    theme_import.set(String::new());
                                                    layout.announce(format!("Theme {name} imported"));
                                                }
                                                Err(error) => theme_error.set(Some(error)),
                                            }
                                        }
                                    >
                                        "Import theme…"
                                    </button>
                                    <button
                                        type="button"
                                        class="btn subtle small"
                                        on:click=move |_| match layout.export_theme() {
                                            Ok(json) => {
                                                theme_error.set(None);
                                                copy_text(json);
                                                layout.announce("Theme JSON copied");
                                            }
                                            Err(error) => theme_error.set(Some(error)),
                                        }
                                    >
                                        "Export theme"
                                    </button>
                                </div>
                                {move || theme_error.get().map(|error| view! { <p class="setting-error" role="alert">{error}</p> })}

                                <h3 class="settings-section-title">"File tree icons"</h3>
                                <label class="setting-row">
                                    <span class="setting-label">"Icon colors"</span>
                                    <select
                                        class="setting-input"
                                        prop:value=move || {
                                            layout.layout.with(|current| current.global.file_icon_style.as_str())
                                        }
                                        on:change=move |event| {
                                            let style = match event_target_value(&event).as_str() {
                                                "monochrome" => FileIconStyle::Monochrome,
                                                "accent" => FileIconStyle::Accent,
                                                _ => FileIconStyle::Colored,
                                            };
                                            layout.update_global(|global| global.file_icon_style = style);
                                        }
                                    >
                                        <option value="colored">"Colored · language icons"</option>
                                        <option value="monochrome">"Monochrome · theme text"</option>
                                        <option value="accent">"Accent · theme accent"</option>
                                    </select>
                                </label>
                                <label class="setting-row">
                                    <span class="setting-label">"Folder tint"</span>
                                    <span class="setting-color-control">
                                        <input
                                            type="color"
                                            aria-label="Folder tint"
                                            disabled=move || {
                                                layout.layout.with(|current| {
                                                    current.global.file_icon_style != FileIconStyle::Colored
                                                })
                                            }
                                            prop:value=move || {
                                                layout.layout.with(|current| current.global.folder_color.clone())
                                            }
                                            on:input=move |event| {
                                                let color = event_target_value(&event);
                                                layout.update_global(|global| global.folder_color = color);
                                            }
                                        />
                                        <code>{move || layout.layout.with(|current| current.global.folder_color.clone())}</code>
                                    </span>
                                </label>
                                <p class="settings-note">
                                    "Folder tint is used in Colored mode. Monochrome and Accent recolor both file and folder icons in the tree only."
                                </p>

                                <h3 class="settings-section-title">"Global appearance"</h3>
                                <label class="setting-row">
                                    <span class="setting-label">"Density"</span>
                                    <select
                                        class="setting-input"
                                        prop:value=move || {
                                            match layout.layout.with(|current| current.global.density) {
                                                Density::Compact => "compact",
                                                Density::Normal => "normal",
                                                Density::Comfortable => "comfortable",
                                            }
                                        }
                                        on:change=move |event| {
                                            let density = match event_target_value(&event).as_str() {
                                                "compact" => Density::Compact,
                                                "comfortable" => Density::Comfortable,
                                                _ => Density::Normal,
                                            };
                                            layout.update_global(|global| global.density = density);
                                        }
                                    >
                                        <option value="compact">"Compact"</option>
                                        <option value="normal">"Normal"</option>
                                        <option value="comfortable">"Comfortable"</option>
                                    </select>
                                </label>
                                {slider_input(
                                    move || format!("{:.2}", layout.layout.with(|l| l.theme.effects.transparency)),
                                    move || format!("{:.0}%", layout.layout.with(|l| l.theme.effects.transparency * 100.0)),
                                    move |value| layout.layout.update(|l| l.theme.effects.transparency = value.clamp(0.0, 1.0) as f32),
                                    0.0,
                                    1.0,
                                    0.05,
                                    "Surface transparency",
                                )}
                                {slider_input(
                                    move || format!("{:.2}", layout.layout.with(|l| l.global.border_opacity)),
                                    move || format!("{:.0}%", layout.layout.with(|l| l.global.border_opacity * 100.0)),
                                    move |value| layout.update_global(|global| global.border_opacity = value.clamp(0.0, 1.0) as f32),
                                    0.0,
                                    1.0,
                                    0.05,
                                    "Border opacity",
                                )}
                                {slider_input(
                                    move || format!("{:.0}", layout.layout.with(|l| l.global.corner_radius)),
                                    move || format!("{}px", layout.layout.with(|l| l.global.corner_radius)),
                                    move |value| layout.update_global(|global| global.corner_radius = value.round().clamp(0.0, f64::from(MAX_CORNER_RADIUS)) as u8),
                                    0.0,
                                    f64::from(MAX_CORNER_RADIUS),
                                    1.0,
                                    "Corner radius",
                                )}
                                {slider_input(
                                    move || format!("{:.2}", layout.layout.with(|l| l.global.ui_scale)),
                                    move || format!("{:.2}×", layout.layout.with(|l| l.global.ui_scale)),
                                    move |value| layout.update_global(|global| global.ui_scale = value.clamp(f64::from(MIN_UI_SCALE), f64::from(MAX_UI_SCALE)) as f32),
                                    f64::from(MIN_UI_SCALE),
                                    f64::from(MAX_UI_SCALE),
                                    0.05,
                                    "UI scale",
                                )}
                                <label class="setting-row">
                                    <span class="setting-label">"UI font"</span>
                                    <select
                                        class="setting-input"
                                        prop:value=move || layout.layout.with(|l| l.global.font_family.clone())
                                        on:change=move |event| {
                                            let value = event_target_value(&event);
                                            layout.update_global(|global| global.font_family = value.clone());
                                            layout.layout.update(|l| l.theme.typography.ui_font = value);
                                        }
                                    >
                                        <option value="Oxanium">"Oxanium"</option>
                                        <option value="system-ui">"System UI"</option>
                                        <option value="monospace">"Monospace"</option>
                                        {coding_font_options()}
                                    </select>
                                </label>
                                <label class="setting-row">
                                    <span class="setting-label">"Mono font"</span>
                                    <select
                                        class="setting-input"
                                        prop:value=move || {
                                            mono_font_choice(
                                                &layout.layout.with(|l| l.theme.typography.mono_font.clone()),
                                            )
                                        }
                                        on:change=move |event| {
                                            let value = event_target_value(&event);
                                            let font = match value.as_str() {
                                                "Oxanium" => "Oxanium".to_owned(),
                                                "monospace" => "monospace".to_owned(),
                                                "system" => "\"SFMono-Regular\", \"SF Mono\", \"JetBrains Mono\", Menlo, Monaco, Consolas, monospace".to_owned(),
                                                name => format!("\"{name}\", monospace"),
                                            };
                                            layout.layout.update(|l| l.theme.typography.mono_font = font);
                                        }
                                    >
                                        <option value="Oxanium">"Oxanium"</option>
                                        <option value="monospace">"Monospace"</option>
                                        <option value="system">"System monospace stack"</option>
                                        {coding_font_options()}
                                    </select>
                                </label>
                                {number_input(
                                    move || layout.layout.with(|l| l.global.font_size.to_string()),
                                    move |value| layout.update_global(|global| global.font_size = value.round().clamp(f64::from(MIN_FONT_SIZE), f64::from(MAX_FONT_SIZE)) as u8),
                                    f64::from(MIN_FONT_SIZE),
                                    f64::from(MAX_FONT_SIZE),
                                    1.0,
                                    "UI font size",
                                )}
                                {number_input(
                                    move || layout.layout.with(|l| l.theme.typography.mono_size.to_string()),
                                    move |value| layout.layout.update(|l| l.theme.typography.mono_size = value.round().clamp(f64::from(MIN_FONT_SIZE), f64::from(MAX_FONT_SIZE)) as u8),
                                    f64::from(MIN_FONT_SIZE),
                                    f64::from(MAX_FONT_SIZE),
                                    1.0,
                                    "Mono font size",
                                )}
                                {number_input(
                                    move || layout.layout.with(|l| l.global.icon_size.to_string()),
                                    move |value| layout.update_global(|global| global.icon_size = value.round().clamp(f64::from(MIN_ICON_SIZE), f64::from(MAX_ICON_SIZE)) as u8),
                                    f64::from(MIN_ICON_SIZE),
                                    f64::from(MAX_ICON_SIZE),
                                    1.0,
                                    "Icon size",
                                )}

                                <h3 class="settings-section-title">"Wallpaper"</h3>
                                {move || match layout.wallpaper_file.get() {
                                    Some(info) => {
                                        let preview = format!(
                                            "background-image: url(\"{}\");",
                                            wallpaper_url(&info),
                                        );
                                        view! {
                                            <div class="wallpaper-setting-preview">
                                                <div class="wallpaper-thumb" style=preview></div>
                                                <div class="wallpaper-meta">
                                                    <span class="wallpaper-name">{info.name.clone()}</span>
                                                    <span class="wallpaper-hint">
                                                        "Copied to neema's config folder on this device."
                                                    </span>
                                                </div>
                                            </div>
                                        }
                                            .into_any()
                                    }
                                    None => {
                                        view! {
                                            <p class="settings-note">
                                                "Choose an image from your device to use as the workbench background. The image is copied into neema's config folder."
                                            </p>
                                        }
                                            .into_any()
                                    }
                                }}
                                <div class="settings-button-row">
                                    <button
                                        type="button"
                                        class="btn subtle small"
                                        disabled=move || wallpaper_picking.get()
                                        on:click=move |_| {
                                            if wallpaper_picking.get_untracked() {
                                                return;
                                            }
                                            wallpaper_picking.set(true);
                                            wallpaper_error.set(None);
                                            spawn_local(async move {
                                                let result = crate::tauri_api::pick_wallpaper().await;
                                                wallpaper_picking.set(false);
                                                match result {
                                                    Ok(Some(info)) => {
                                                        if layout.settings_open.get_untracked() {
                                                            layout.wallpaper_file.set(Some(info));
                                                            layout.announce("Wallpaper updated");
                                                        } else if let Err(error) =
                                                            crate::tauri_api::discard_wallpaper().await
                                                        {
                                                            tracing::warn!(%error, "could not discard wallpaper");
                                                        }
                                                    }
                                                    Ok(None) => {}
                                                    Err(error) => wallpaper_error.set(Some(error.message)),
                                                }
                                            });
                                        }
                                    >
                                        {move || {
                                            if wallpaper_picking.get() {
                                                "Choosing…"
                                            } else if layout.wallpaper_file.get().is_some() {
                                                "Change image…"
                                            } else {
                                                "Choose image…"
                                            }
                                        }}
                                    </button>
                                    <button
                                        type="button"
                                        class="btn subtle small"
                                        disabled=move || layout.wallpaper_file.get().is_none()
                                        on:click=move |_| {
                                            layout.wallpaper_file.set(None);
                                            wallpaper_error.set(None);
                                        }
                                    >
                                        "Remove wallpaper"
                                    </button>
                                </div>
                                {move || {
                                    wallpaper_error
                                        .get()
                                        .map(|error| view! { <p class="setting-error" role="alert">{error}</p> })
                                }}
                                <div class="setting-row">
                                    <span class="setting-label">"Show wallpaper"</span>
                                    <label class="setting-check">
                                        <input
                                            type="checkbox"
                                            prop:checked=move || layout.layout.with(|l| l.wallpaper.enabled)
                                            on:change=move |event| {
                                                let enabled = event_target_checked(&event);
                                                layout.update_wallpaper(|wallpaper| wallpaper.enabled = enabled);
                                            }
                                        />
                                        <span>"Enabled"</span>
                                    </label>
                                </div>
                                <label class="setting-row">
                                    <span class="setting-label">"Image fit"</span>
                                    <select
                                        class="setting-input"
                                        prop:value=move || {
                                            match layout.layout.with(|l| l.wallpaper.fit) {
                                                WallpaperFit::Cover => "cover",
                                                WallpaperFit::Contain => "contain",
                                                WallpaperFit::Stretch => "stretch",
                                                WallpaperFit::Center => "center",
                                                WallpaperFit::Tile => "tile",
                                            }
                                        }
                                        on:change=move |event| {
                                            let fit = match event_target_value(&event).as_str() {
                                                "contain" => WallpaperFit::Contain,
                                                "stretch" => WallpaperFit::Stretch,
                                                "center" => WallpaperFit::Center,
                                                "tile" => WallpaperFit::Tile,
                                                _ => WallpaperFit::Cover,
                                            };
                                            layout.update_wallpaper(|wallpaper| wallpaper.fit = fit);
                                        }
                                    >
                                        <option value="cover">"Cover"</option>
                                        <option value="contain">"Contain"</option>
                                        <option value="stretch">"Stretch"</option>
                                        <option value="center">"Center"</option>
                                        <option value="tile">"Tile"</option>
                                    </select>
                                </label>
                                {slider_input(
                                    move || format!("{:.0}", layout.layout.with(|l| l.wallpaper.dim * 100.0)),
                                    move || format!("{:.0}%", layout.layout.with(|l| l.wallpaper.dim * 100.0)),
                                    move |value| layout.update_wallpaper(|wallpaper| {
                                        wallpaper.dim = (value / 100.0) as f32
                                    }),
                                    0.0,
                                    f64::from(MAX_WALLPAPER_DIM * 100.0),
                                    5.0,
                                    "Wallpaper dim",
                                )}
                                {slider_input(
                                    move || format!("{:.0}", layout.layout.with(|l| l.wallpaper.blur)),
                                    move || format!("{:.0}px", layout.layout.with(|l| l.wallpaper.blur)),
                                    move |value| layout.update_wallpaper(|wallpaper| {
                                        wallpaper.blur = value as f32
                                    }),
                                    0.0,
                                    f64::from(MAX_WALLPAPER_BLUR),
                                    1.0,
                                    "Wallpaper blur",
                                )}
                                {slider_input(
                                    move || format!("{:.2}", layout.layout.with(|l| l.wallpaper.panel_opacity)),
                                    move || {
                                        format!(
                                            "{:.0}%",
                                            layout.layout.with(|l| l.wallpaper.panel_opacity * 100.0),
                                        )
                                    },
                                    move |value| layout.update_wallpaper(|wallpaper| {
                                        wallpaper.panel_opacity = value as f32
                                    }),
                                    f64::from(MIN_WALLPAPER_PANEL_OPACITY),
                                    f64::from(MAX_WALLPAPER_PANEL_OPACITY),
                                    0.05,
                                    "Panel opacity",
                                )}
                                <p class="settings-note">
                                    "Lower panel opacity shows more wallpaper; the image is dimmed with the theme background color."
                                </p>

                                <h3 class="settings-section-title">"Theme colors"</h3>
                                <div class="color-grid">
                                    {THEME_COLORS
                                        .iter()
                                        .map(|(key, label)| {
                                            let key_owned = (*key).to_owned();
                                            let key_read = (*key).to_owned();
                                            view! {
                                                <label class="color-field">
                                                    <input
                                                        type="color"
                                                        prop:value=move || {
                                                            theme_color_get(
                                                                &layout.layout.with(|l| l.theme.clone()),
                                                                &key_read,
                                                            )
                                                        }
                                                        on:input=move |event| {
                                                            update_token_color(
                                                                layout,
                                                                key_owned.clone(),
                                                                event_target_value(&event),
                                                            );
                                                        }
                                                    />
                                                    <span>{*label}</span>
                                                </label>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            </div>
                        </Show>

                        <Show when=move || layout.settings_tab.get() == SettingsTab::Layout>
                            <div class="settings-section">
                                <h3 class="settings-section-title">"Layout sizes"</h3>
                                {number_input(
                                    move || format!("{:.0}", layout.sidebar_width()),
                                    move |value| layout.set_sidebar_width(value),
                                    180.0,
                                    480.0,
                                    8.0,
                                    "Sidebar width",
                                )}
                                {number_input(
                                    move || format!("{:.0}", layout.panel_height()),
                                    move |value| layout.set_panel_height(value),
                                    120.0,
                                    2000.0,
                                    8.0,
                                    "Bottom panel height",
                                )}
                                <div class="settings-button-row">
                                    <button
                                        type="button"
                                        class="btn subtle small"
                                        on:click=move |_| {
                                            layout.reset_sidebar_width();
                                            layout.reset_panel_height();
                                        }
                                    >
                                        "Reset defaults"
                                    </button>
                                </div>
                                <p class="settings-note">
                                    "Panel height stays at or below 70% of the viewport and sidebar width stays between 180px and 480px."
                                </p>
                            </div>
                        </Show>

                        <Show when=move || layout.settings_tab.get() == SettingsTab::Regions>
                            <div class="settings-section">
                                <h3 class="settings-section-title">"Regions"</h3>
                                {RegionId::ALL
                                    .into_iter()
                                    .map(|region| view! { <RegionSettingsRow layout=layout region=region /> })
                                    .collect_view()}
                            </div>
                        </Show>

                        <Show when=move || layout.settings_tab.get() == SettingsTab::Profiles>
                            <div class="settings-section">
                                <h3 class="settings-section-title">"Layout profiles"</h3>
                                <label class="setting-row">
                                    <span class="setting-label">"Profile name"</span>
                                    <input
                                        class="setting-input"
                                        type="text"
                                        placeholder="New profile name"
                                        prop:value=move || profile_name.get()
                                        on:input=move |event| profile_name.set(event_target_value(&event))
                                    />
                                </label>
                                <div class="settings-button-row">
                                    <button
                                        type="button"
                                        class="btn subtle small"
                                        on:click=move |_| {
                                            match layout.save_profile(&profile_name.get_untracked()) {
                                                Ok(()) => {
                                                    profile_error.set(None);
                                                    profile_name.set(String::new());
                                                }
                                                Err(error) => profile_error.set(Some(error)),
                                            }
                                        }
                                    >
                                        "Save profile"
                                    </button>
                                </div>
                                {move || profile_error.get().map(|error| view! { <p class="setting-error" role="alert">{error}</p> })}
                                <div class="profile-list">
                                    {move || {
                                        let profiles = layout.profiles.get();
                                        list_profiles_with(&profiles)
                                            .into_iter()
                                            .map(|name| {
                                                let load_name = name.clone();
                                                let delete_name = name.clone();
                                                let export_name = name.clone();
                                                view! {
                                                    <div class="profile-row">
                                                        <span class="profile-name">{name}</span>
                                                        <button
                                                            type="button"
                                                            class="btn subtle small"
                                                            on:click=move |_| {
                                                                if let Err(error) = layout.load_profile(&load_name) {
                                                                    profile_error.set(Some(error));
                                                                } else {
                                                                    profile_error.set(None);
                                                                }
                                                            }
                                                        >
                                                            "Load"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="btn subtle small"
                                                            on:click=move |_| {
                                                                match layout.export_profile(&export_name) {
                                                                    Ok(json) => {
                                                                        profile_error.set(None);
                                                                        profile_export.set(json);
                                                                    }
                                                                    Err(error) => profile_error.set(Some(error)),
                                                                }
                                                            }
                                                        >
                                                            "Export"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="btn subtle small"
                                                            on:click=move |_| {
                                                                if let Err(error) = layout.delete_profile(&delete_name) {
                                                                    profile_error.set(Some(error));
                                                                } else {
                                                                    profile_error.set(None);
                                                                }
                                                            }
                                                        >
                                                            "Delete"
                                                        </button>
                                                    </div>
                                                }
                                            })
                                            .collect_view()
                                    }}
                                </div>
                                <label class="setting-row">
                                    <span class="setting-label">"Exported profile JSON"</span>
                                    <textarea
                                        class="setting-input setting-textarea"
                                        rows="3"
                                        prop:value=move || profile_export.get()
                                        on:input=move |event| profile_export.set(event_target_value(&event))
                                    ></textarea>
                                </label>
                                <div class="settings-button-row">
                                    <button
                                        type="button"
                                        class="btn subtle small"
                                        on:click=move |_| copy_text(profile_export.get_untracked())
                                    >
                                        "Copy JSON"
                                    </button>
                                </div>
                                <label class="setting-row">
                                    <span class="setting-label">"Import profile JSON"</span>
                                    <textarea
                                        class="setting-input setting-textarea"
                                        rows="3"
                                        placeholder="Paste exported profile JSON"
                                        prop:value=move || profile_import.get()
                                        on:input=move |event| profile_import.set(event_target_value(&event))
                                    ></textarea>
                                </label>
                                <div class="settings-button-row">
                                    <button
                                        type="button"
                                        class="btn subtle small"
                                        on:click=move |_| {
                                            match layout.import_profile(&profile_import.get_untracked()) {
                                                Ok(name) => {
                                                    profile_error.set(None);
                                                    profile_import.set(String::new());
                                                    layout.announce(format!("Profile {name} imported"));
                                                }
                                                Err(error) => profile_error.set(Some(error)),
                                            }
                                        }
                                    >
                                        "Import profile"
                                    </button>
                                </div>
                            </div>
                        </Show>

                        <Show when=move || layout.settings_tab.get() == SettingsTab::Shortcuts>
                            <div class="settings-section">
                                <h3 class="settings-section-title">"Shortcuts (read-only)"</h3>
                                <table class="shortcuts-settings-table">
                                    <thead>
                                        <tr>
                                            <th>"Shortcut"</th>
                                            <th>"Action"</th>
                                            <th>"Notes"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {SHORTCUTS
                                            .iter()
                                            .map(|shortcut| {
                                                view! {
                                                    <tr class:conflict=!shortcut.note.is_empty()>
                                                        <td><kbd>{shortcut.chord}</kbd></td>
                                                        <td>{shortcut.action}</td>
                                                        <td>{shortcut.note}</td>
                                                    </tr>
                                                }
                                            })
                                            .collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        </Show>

                        <Show when=move || layout.settings_tab.get() == SettingsTab::Advanced>
                            <div class="settings-section">
                                <h3 class="settings-section-title">"Advanced"</h3>
                                <div class="settings-button-row wrap">
                                    <button
                                        type="button"
                                        class="btn subtle small"
                                        on:click=move |_| layout.reset_all()
                                    >
                                        "Reset all"
                                    </button>
                                    <button
                                        type="button"
                                        class="btn subtle small"
                                        on:click=move |_| layout.reset_layout_only()
                                    >
                                        "Reset layout only"
                                    </button>
                                    <button
                                        type="button"
                                        class="btn subtle small"
                                        on:click=move |_| layout.reset_theme_only()
                                    >
                                        "Reset theme only"
                                    </button>
                                    <button
                                        type="button"
                                        class="btn subtle small"
                                        on:click=move |_| {
                                            match layout.export_full_config() {
                                                Ok(json) => {
                                                    advanced_error.set(None);
                                                    advanced_export.set(json);
                                                    copy_text(layout.export_full_config().unwrap_or_default());
                                                }
                                                Err(error) => advanced_error.set(Some(error)),
                                            }
                                        }
                                    >
                                        "Export full config"
                                    </button>
                                </div>
                                {move || advanced_error.get().map(|error| view! { <p class="setting-error" role="alert">{error}</p> })}
                                <label class="setting-row">
                                    <span class="setting-label">"Full configuration JSON"</span>
                                    <textarea
                                        class="setting-input setting-textarea tall"
                                        rows="8"
                                        prop:value=move || advanced_export.get()
                                        on:input=move |event| advanced_export.set(event_target_value(&event))
                                    ></textarea>
                                </label>
                            </div>
                        </Show>
                    </div>
                        </section>
                    </div>
                    <footer class="settings-footer">
                        <span class="settings-note">"Changes preview live. Cancel restores the snapshot before opening settings."</span>
                        <div class="settings-button-row">
                            <button
                                type="button"
                                class="btn subtle small"
                                on:click=move |_| layout.cancel_settings()
                            >
                                "Cancel"
                            </button>
                            <button
                                type="button"
                                class="btn primary small"
                                on:click=move |_| layout.apply_settings()
                            >
                                "Apply"
                            </button>
                        </div>
                    </footer>
                </div>
            </div>
        </Show>
    }
}
