use std::cell::Cell;
use std::rc::Rc;

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

pub const LAYOUT_STORAGE_KEY: &str = "neema.layout.v1";
pub const LAYOUT_PERSIST_DEBOUNCE_MS: i32 = 150;

pub const SIDEBAR_WIDTH_DEFAULT: f64 = 260.0;
pub const SIDEBAR_WIDTH_MIN: f64 = 180.0;
pub const SIDEBAR_WIDTH_MAX: f64 = 480.0;

pub const PANEL_HEIGHT_DEFAULT: f64 = 280.0;
pub const PANEL_HEIGHT_MIN: f64 = 120.0;
pub const PANEL_HEIGHT_VIEWPORT_RATIO: f64 = 0.7;

const FALLBACK_VIEWPORT_HEIGHT: f64 = 800.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PersistedLayout {
    pub sidebar_width: f64,
    pub panel_height: f64,
}

impl Default for PersistedLayout {
    fn default() -> Self {
        Self {
            sidebar_width: SIDEBAR_WIDTH_DEFAULT,
            panel_height: PANEL_HEIGHT_DEFAULT,
        }
    }
}

impl PersistedLayout {
    pub fn clamped(self, viewport_height: f64) -> Self {
        Self {
            sidebar_width: clamp_sidebar_width(self.sidebar_width),
            panel_height: clamp_panel_height(self.panel_height, viewport_height),
        }
    }
}

/// Clamp the explorer width into its allowed range.
pub fn clamp_sidebar_width(width: f64) -> f64 {
    if !width.is_finite() {
        return SIDEBAR_WIDTH_DEFAULT;
    }
    width.clamp(SIDEBAR_WIDTH_MIN, SIDEBAR_WIDTH_MAX)
}

/// Highest panel height allowed for a viewport.
pub fn panel_max_height(viewport_height: f64) -> f64 {
    let viewport = if viewport_height.is_finite() && viewport_height > 0.0 {
        viewport_height
    } else {
        FALLBACK_VIEWPORT_HEIGHT
    };
    (viewport * PANEL_HEIGHT_VIEWPORT_RATIO).max(PANEL_HEIGHT_MIN)
}

/// Clamp the bottom panel height into its allowed range for the viewport.
pub fn clamp_panel_height(height: f64, viewport_height: f64) -> f64 {
    let max = panel_max_height(viewport_height);
    if !height.is_finite() {
        return PANEL_HEIGHT_DEFAULT.clamp(PANEL_HEIGHT_MIN, max);
    }
    height.clamp(PANEL_HEIGHT_MIN, max)
}

/// Serialize layout state for localStorage.
pub fn serialize_layout(layout: &PersistedLayout) -> Option<String> {
    serde_json::to_string(layout).ok()
}

/// Parse persisted layout JSON. Non-finite values and values outside the
/// hard bounds are rejected so corrupt storage falls back to defaults.
pub fn deserialize_layout(input: &str) -> Option<PersistedLayout> {
    let layout: PersistedLayout = serde_json::from_str(input).ok()?;
    if !layout.sidebar_width.is_finite() || !layout.panel_height.is_finite() {
        return None;
    }
    if !(SIDEBAR_WIDTH_MIN..=SIDEBAR_WIDTH_MAX).contains(&layout.sidebar_width) {
        return None;
    }
    if layout.panel_height < PANEL_HEIGHT_MIN {
        return None;
    }
    Some(layout)
}

/// Load persisted layout JSON and clamp it for the current viewport.
pub fn restore_layout(input: &str, viewport_height: f64) -> Option<PersistedLayout> {
    deserialize_layout(input).map(|layout| layout.clamped(viewport_height))
}

/// Read the stored layout or fall back to defaults clamped for the viewport.
pub fn load_layout_for_viewport(raw: Option<&str>, viewport_height: f64) -> PersistedLayout {
    let defaults = PersistedLayout::default().clamped(viewport_height);
    raw.and_then(|text| restore_layout(text, viewport_height))
        .unwrap_or(defaults)
}

pub fn viewport_height() -> f64 {
    web_sys::window()
        .and_then(|window| window.inner_height().ok())
        .and_then(|value| value.as_f64())
        .filter(|height| height.is_finite() && *height > 0.0)
        .unwrap_or(FALLBACK_VIEWPORT_HEIGHT)
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window().and_then(|window| window.local_storage().ok().flatten())
}

pub fn save_layout_snapshot(layout: &PersistedLayout) {
    let Some(storage) = storage() else {
        return;
    };
    let Some(json) = serialize_layout(layout) else {
        return;
    };
    let _ = storage.set_item(LAYOUT_STORAGE_KEY, &json);
}

fn load_layout_from_storage() -> PersistedLayout {
    let height = viewport_height();
    let raw = storage().and_then(|storage| storage.get_item(LAYOUT_STORAGE_KEY).ok().flatten());
    load_layout_for_viewport(raw.as_deref(), height)
}

#[derive(Clone, Copy)]
pub struct LayoutState {
    pub sidebar_width: RwSignal<f64>,
    pub panel_height: RwSignal<f64>,
}

impl LayoutState {
    pub fn new() -> Self {
        let stored = load_layout_from_storage();
        Self {
            sidebar_width: RwSignal::new(stored.sidebar_width),
            panel_height: RwSignal::new(stored.panel_height),
        }
    }

    pub fn snapshot(self) -> PersistedLayout {
        PersistedLayout {
            sidebar_width: self.sidebar_width.get_untracked(),
            panel_height: self.panel_height.get_untracked(),
        }
    }

    /// Persist layout changes after a 150 ms quiet period.
    pub fn install_persistence(self) {
        let generation = Rc::new(Cell::new(0_u64));
        Effect::new(move |_| {
            let snapshot = PersistedLayout {
                sidebar_width: self.sidebar_width.get(),
                panel_height: self.panel_height.get(),
            };
            let current = generation.get().wrapping_add(1);
            generation.set(current);
            let Some(window) = web_sys::window() else {
                return;
            };
            let generation = Rc::clone(&generation);
            let callback = Closure::once_into_js(move || {
                if generation.get() == current {
                    save_layout_snapshot(&snapshot);
                }
            });
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.unchecked_ref(),
                LAYOUT_PERSIST_DEBOUNCE_MS,
            );
        });
    }

    pub fn reclamp_for_viewport(self) {
        let height = viewport_height();
        self.sidebar_width
            .update(|width| *width = clamp_sidebar_width(*width));
        self.panel_height
            .update(|panel| *panel = clamp_panel_height(*panel, height));
    }

    pub fn set_sidebar_width(self, width: f64) {
        self.sidebar_width.set(clamp_sidebar_width(width));
    }

    pub fn set_panel_height(self, height: f64) {
        self.panel_height
            .set(clamp_panel_height(height, viewport_height()));
    }

    pub fn panel_max_height(self) -> f64 {
        panel_max_height(viewport_height())
    }

    pub fn reset_sidebar_width(self) {
        self.sidebar_width.set(SIDEBAR_WIDTH_DEFAULT);
    }

    pub fn reset_panel_height(self) {
        self.panel_height
            .set(clamp_panel_height(PANEL_HEIGHT_DEFAULT, viewport_height()));
    }
}

impl Default for LayoutState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_sidebar_width_to_its_limits() {
        assert_eq!(clamp_sidebar_width(100.0), SIDEBAR_WIDTH_MIN);
        assert_eq!(clamp_sidebar_width(320.0), 320.0);
        assert_eq!(clamp_sidebar_width(900.0), SIDEBAR_WIDTH_MAX);
        assert_eq!(clamp_sidebar_width(f64::NAN), SIDEBAR_WIDTH_DEFAULT);
        assert_eq!(clamp_sidebar_width(f64::INFINITY), SIDEBAR_WIDTH_DEFAULT);
    }

    #[test]
    fn clamps_panel_height_to_viewport_ratio() {
        assert_eq!(clamp_panel_height(80.0, 800.0), PANEL_HEIGHT_MIN);
        assert_eq!(clamp_panel_height(280.0, 800.0), 280.0);
        assert_eq!(clamp_panel_height(700.0, 800.0), 560.0);
        assert_eq!(clamp_panel_height(f64::NAN, 800.0), PANEL_HEIGHT_DEFAULT);
        assert_eq!(clamp_panel_height(280.0, f64::NAN), 280.0);
    }

    #[test]
    fn serializes_and_deserializes_layout() {
        let layout = PersistedLayout {
            sidebar_width: 300.0,
            panel_height: 240.0,
        };
        let json = serialize_layout(&layout).expect("serialize");
        assert_eq!(deserialize_layout(&json), Some(layout));
    }

    #[test]
    fn rejects_corrupt_and_out_of_range_layout_json() {
        assert!(deserialize_layout("not json").is_none());
        assert!(deserialize_layout(r#"{"sidebar_width":100,"panel_height":240}"#).is_none());
        assert!(deserialize_layout(r#"{"sidebar_width":900,"panel_height":240}"#).is_none());
        assert!(deserialize_layout(r#"{"sidebar_width":260,"panel_height":50}"#).is_none());
        assert!(deserialize_layout(r#"{"sidebar_width":null,"panel_height":240}"#).is_none());
    }

    #[test]
    fn restores_and_clamps_layout_for_viewport() {
        let raw = r#"{"sidebar_width":400,"panel_height":700}"#;
        let restored = restore_layout(raw, 800.0).expect("valid layout");
        assert_eq!(restored.sidebar_width, 400.0);
        assert_eq!(restored.panel_height, 560.0);

        let defaults = load_layout_for_viewport(Some("broken"), 500.0);
        assert_eq!(defaults, PersistedLayout::default().clamped(500.0));
        assert_eq!(defaults.panel_height, 280.0);

        let small = load_layout_for_viewport(None, 300.0);
        assert_eq!(small.panel_height, 210.0);
    }
}
