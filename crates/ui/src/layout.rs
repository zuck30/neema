use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::tauri_api::{self, WallpaperInfo};

pub const LEGACY_LAYOUT_STORAGE_KEY: &str = "neema.layout.v1";
pub const LAYOUT_STORAGE_KEY: &str = "neema.workbench.v2";
pub const PROFILES_STORAGE_KEY: &str = "neema.profiles.v1";
pub const LAYOUT_PERSIST_DEBOUNCE_MS: i32 = 150;

pub const SIDEBAR_WIDTH_DEFAULT: f64 = 238.0;
pub const SIDEBAR_WIDTH_MIN: f64 = 180.0;
pub const SIDEBAR_WIDTH_MAX: f64 = 480.0;

pub const PANEL_HEIGHT_DEFAULT: f64 = 336.9;
pub const PANEL_HEIGHT_MIN: f64 = 120.0;
pub const PANEL_HEIGHT_VIEWPORT_RATIO: f64 = 0.7;

pub const DEFAULT_VIEWPORT_WIDTH: f64 = 1109.0;
pub const DEFAULT_VIEWPORT_HEIGHT: f64 = 727.0;
pub const FALLBACK_VIEWPORT_WIDTH: f64 = 1220.0;
pub const FALLBACK_VIEWPORT_HEIGHT: f64 = 800.0;

pub const DEFAULT_CORNER_RADIUS: u8 = 6;
pub const MAX_CORNER_RADIUS: u8 = 16;
pub const MAX_PANEL_GAP: u8 = 24;
pub const MIN_UI_SCALE: f32 = 0.5;
pub const MAX_UI_SCALE: f32 = 2.0;
pub const MIN_FONT_SIZE: u8 = 9;
pub const MAX_FONT_SIZE: u8 = 24;
pub const MIN_ICON_SIZE: u8 = 10;
pub const MAX_ICON_SIZE: u8 = 48;
pub const DEFAULT_SNAP_DISTANCE: f64 = 8.0;
pub const FLOATING_MOVE_STEP: f64 = 16.0;

pub const DEFAULT_WALLPAPER_DIM: f32 = 0.2;
pub const MAX_WALLPAPER_DIM: f32 = 0.9;
pub const DEFAULT_WALLPAPER_BLUR: f32 = 0.0;
pub const MAX_WALLPAPER_BLUR: f32 = 40.0;
pub const DEFAULT_WALLPAPER_PANEL_OPACITY: f32 = 0.82;
pub const MIN_WALLPAPER_PANEL_OPACITY: f32 = 0.35;
pub const MAX_WALLPAPER_PANEL_OPACITY: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RegionId {
    TitleBar,
    ActivityBar,
    Explorer,
    Editor,
    BottomPanel,
    StatusBar,
}

impl RegionId {
    pub const ALL: [RegionId; 6] = [
        RegionId::TitleBar,
        RegionId::ActivityBar,
        RegionId::Explorer,
        RegionId::Editor,
        RegionId::BottomPanel,
        RegionId::StatusBar,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::TitleBar => "Title Bar",
            Self::ActivityBar => "Activity Bar",
            Self::Explorer => "Explorer",
            Self::Editor => "Editor",
            Self::BottomPanel => "Bottom Panel",
            Self::StatusBar => "Status Bar",
        }
    }

    pub fn element_id(self) -> &'static str {
        match self {
            Self::TitleBar => "title-bar",
            Self::ActivityBar => "activity-bar",
            Self::Explorer => "explorer",
            Self::Editor => "editor",
            Self::BottomPanel => "bottom-panel",
            Self::StatusBar => "status-bar",
        }
    }

    fn index(self) -> usize {
        match self {
            Self::TitleBar => 0,
            Self::ActivityBar => 1,
            Self::Explorer => 2,
            Self::Editor => 3,
            Self::BottomPanel => 4,
            Self::StatusBar => 5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DockSide {
    Left,
    Right,
    Bottom,
    Float,
}

impl DockSide {
    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Bottom => "Bottom",
            Self::Float => "Float",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

impl Size {
    pub const fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionConfig {
    pub visible: bool,
    pub floating: bool,
    pub dock: DockSide,
    pub rect: Rect,
    pub min_size: Size,
    pub max_size: Option<Size>,
    pub z: i32,
}

impl RegionConfig {
    pub fn default_for(region: RegionId) -> Self {
        let rect = default_region_rect(region);
        let min_size = default_region_min(region);
        let max_size = default_region_max(region);
        let dock = match region {
            RegionId::Explorer | RegionId::ActivityBar | RegionId::Editor => DockSide::Left,
            RegionId::TitleBar | RegionId::BottomPanel | RegionId::StatusBar => DockSide::Bottom,
        };
        Self {
            visible: true,
            floating: false,
            dock,
            rect,
            min_size,
            max_size,
            z: region.index() as i32,
        }
    }
}

pub fn default_region_rect(region: RegionId) -> Rect {
    match region {
        RegionId::TitleBar => Rect::new(0.0, 0.0, DEFAULT_VIEWPORT_WIDTH, 38.0),
        RegionId::ActivityBar => Rect::new(8.0, 25.0, 46.0, 702.0),
        RegionId::Explorer => Rect::new(56.0, 25.0, SIDEBAR_WIDTH_DEFAULT, 702.0),
        RegionId::Editor => Rect::new(221.0, 46.0, 888.0, 414.0),
        RegionId::BottomPanel => Rect::new(221.0, 218.1, 888.0, PANEL_HEIGHT_DEFAULT),
        RegionId::StatusBar => Rect::new(
            0.0,
            DEFAULT_VIEWPORT_HEIGHT - 22.0,
            DEFAULT_VIEWPORT_WIDTH,
            22.0,
        ),
    }
}

fn default_region_min(region: RegionId) -> Size {
    match region {
        RegionId::TitleBar => Size::new(320.0, 30.0),
        RegionId::ActivityBar => Size::new(46.0, 120.0),
        RegionId::Explorer => Size::new(SIDEBAR_WIDTH_MIN, 120.0),
        RegionId::Editor => Size::new(240.0, 120.0),
        RegionId::BottomPanel => Size::new(200.0, PANEL_HEIGHT_MIN),
        RegionId::StatusBar => Size::new(240.0, 22.0),
    }
}

fn default_region_max(region: RegionId) -> Option<Size> {
    match region {
        RegionId::Explorer => Some(Size::new(SIDEBAR_WIDTH_MAX, 4000.0)),
        RegionId::ActivityBar => Some(Size::new(46.0, 4000.0)),
        RegionId::StatusBar => Some(Size::new(4000.0, 28.0)),
        RegionId::TitleBar => Some(Size::new(4000.0, 52.0)),
        RegionId::BottomPanel | RegionId::Editor => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Density {
    Compact,
    Normal,
    Comfortable,
}

impl Density {
    pub fn row_height(self) -> u16 {
        match self {
            Self::Compact => 22,
            Self::Normal => 24,
            Self::Comfortable => 28,
        }
    }

    pub fn status_height(self) -> u16 {
        match self {
            Self::Compact => 20,
            Self::Normal => 22,
            Self::Comfortable => 26,
        }
    }

    pub fn tab_height(self) -> u16 {
        match self {
            Self::Compact => 30,
            Self::Normal => 34,
            Self::Comfortable => 38,
        }
    }

    pub fn padding(self) -> u16 {
        match self {
            Self::Compact => 2,
            Self::Normal => 4,
            Self::Comfortable => 7,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Normal => "Normal",
            Self::Comfortable => "Comfortable",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileIconStyle {
    #[default]
    Colored,
    Monochrome,
    Accent,
}

impl FileIconStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Colored => "colored",
            Self::Monochrome => "monochrome",
            Self::Accent => "accent",
        }
    }
}

pub const DEFAULT_UI_FONT: &str = "DotMatrix Mono";
pub const DEFAULT_FOLDER_COLOR: &str = "#00fdff";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayoutGlobal {
    pub density: Density,
    pub corner_radius: u8,
    pub panel_gap: u8,
    pub border_opacity: f32,
    pub font_family: String,
    pub font_size: u8,
    pub icon_size: u8,
    pub ui_scale: f32,
    #[serde(default)]
    pub file_icon_style: FileIconStyle,
    #[serde(default = "default_folder_color")]
    pub folder_color: String,
}

fn default_folder_color() -> String {
    DEFAULT_FOLDER_COLOR.into()
}

impl Default for LayoutGlobal {
    fn default() -> Self {
        Self {
            density: Density::Normal,
            corner_radius: DEFAULT_CORNER_RADIUS,
            panel_gap: 8,
            border_opacity: 1.0,
            font_family: DEFAULT_UI_FONT.into(),
            font_size: 20,
            icon_size: 20,
            ui_scale: 1.0,
            file_icon_style: FileIconStyle::Colored,
            folder_color: default_folder_color(),
        }
    }
}

impl LayoutGlobal {
    pub fn clamped(&self) -> Result<Self, String> {
        if !self.border_opacity.is_finite() || !self.ui_scale.is_finite() {
            return Err("layout scale and opacity must be finite".into());
        }
        Ok(Self {
            density: self.density,
            corner_radius: self.corner_radius.min(MAX_CORNER_RADIUS),
            panel_gap: self.panel_gap.min(MAX_PANEL_GAP),
            border_opacity: self.border_opacity.clamp(0.0, 1.0),
            font_family: if self.font_family.trim().is_empty() {
                DEFAULT_UI_FONT.into()
            } else {
                self.font_family.clone()
            },
            font_size: self.font_size.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE),
            icon_size: self.icon_size.clamp(MIN_ICON_SIZE, MAX_ICON_SIZE),
            ui_scale: self.ui_scale.clamp(MIN_UI_SCALE, MAX_UI_SCALE),
            file_icon_style: self.file_icon_style,
            folder_color: if is_valid_color(&self.folder_color) {
                self.folder_color.clone()
            } else {
                default_folder_color()
            },
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurfaceTokens {
    pub bg: String,
    pub bg_elevated: String,
    pub bg_overlay: String,
    pub bg_hover: String,
    pub bg_active: String,
    pub bg_input: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BorderTokens {
    pub border: String,
    pub border_strong: String,
    pub focus_ring: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextTokens {
    pub text: String,
    pub text_muted: String,
    pub text_disabled: String,
    pub text_inverse: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccentTokens {
    pub accent: String,
    pub accent_hover: String,
    pub accent_soft: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SemanticTokens {
    pub success: String,
    pub warning: String,
    pub error: String,
    pub info: String,
    pub dirty: String,
    pub modified: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnsiPalette {
    pub black: String,
    pub red: String,
    pub green: String,
    pub yellow: String,
    pub blue: String,
    pub magenta: String,
    pub cyan: String,
    pub white: String,
    pub bright_black: String,
    pub bright_red: String,
    pub bright_green: String,
    pub bright_yellow: String,
    pub bright_blue: String,
    pub bright_magenta: String,
    pub bright_cyan: String,
    pub bright_white: String,
}

impl AnsiPalette {
    pub fn entries(&self) -> Vec<(&'static str, &str)> {
        vec![
            ("black", &self.black),
            ("red", &self.red),
            ("green", &self.green),
            ("yellow", &self.yellow),
            ("blue", &self.blue),
            ("magenta", &self.magenta),
            ("cyan", &self.cyan),
            ("white", &self.white),
            ("bright_black", &self.bright_black),
            ("bright_red", &self.bright_red),
            ("bright_green", &self.bright_green),
            ("bright_yellow", &self.bright_yellow),
            ("bright_blue", &self.bright_blue),
            ("bright_magenta", &self.bright_magenta),
            ("bright_cyan", &self.bright_cyan),
            ("bright_white", &self.bright_white),
        ]
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerminalTokens {
    pub term_bg: String,
    pub term_fg: String,
    pub term_cursor: String,
    pub term_selection: String,
    pub ansi: AnsiPalette,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SyntaxTokens {
    pub keyword: String,
    pub string: String,
    pub number: String,
    pub comment: String,
    pub function: String,
    #[serde(rename = "type")]
    pub ty: String,
    pub operator: String,
    pub punctuation: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectTokens {
    pub shadow_sm: String,
    pub shadow_md: String,
    pub shadow_lg: String,
    pub blur_surface: bool,
    pub transparency: f32,
    pub corner_radius: u8,
    pub border_opacity: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypographyTokens {
    pub ui_font: String,
    pub mono_font: String,
    pub ui_size: u8,
    pub mono_size: u8,
    pub line_height: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeTokens {
    pub surfaces: SurfaceTokens,
    pub borders: BorderTokens,
    pub text: TextTokens,
    pub accent: AccentTokens,
    pub semantic: SemanticTokens,
    pub terminal: TerminalTokens,
    pub syntax: SyntaxTokens,
    pub effects: EffectTokens,
    pub typography: TypographyTokens,
}

impl ThemeTokens {
    pub fn validate(&self) -> Result<Self, String> {
        let colors = self.color_fields();
        for (name, color) in &colors {
            if !is_valid_color(color) {
                return Err(format!("invalid color for {name}: {color}"));
            }
        }
        if !self.effects.transparency.is_finite()
            || !self.effects.border_opacity.is_finite()
            || !self.typography.line_height.is_finite()
        {
            return Err("theme numeric values must be finite".into());
        }
        if self.typography.ui_font.trim().is_empty()
            || self.typography.mono_font.trim().is_empty()
            || self.effects.shadow_sm.trim().is_empty()
            || self.effects.shadow_md.trim().is_empty()
            || self.effects.shadow_lg.trim().is_empty()
        {
            return Err("theme fonts and shadows are required".into());
        }
        Ok(Self {
            surfaces: self.surfaces.clone(),
            borders: self.borders.clone(),
            text: self.text.clone(),
            accent: self.accent.clone(),
            semantic: self.semantic.clone(),
            terminal: self.terminal.clone(),
            syntax: self.syntax.clone(),
            effects: EffectTokens {
                shadow_sm: self.effects.shadow_sm.clone(),
                shadow_md: self.effects.shadow_md.clone(),
                shadow_lg: self.effects.shadow_lg.clone(),
                blur_surface: self.effects.blur_surface,
                transparency: self.effects.transparency.clamp(0.0, 1.0),
                corner_radius: self.effects.corner_radius.min(MAX_CORNER_RADIUS),
                border_opacity: self.effects.border_opacity.clamp(0.0, 1.0),
            },
            typography: TypographyTokens {
                ui_font: self.typography.ui_font.clone(),
                mono_font: self.typography.mono_font.clone(),
                ui_size: self.typography.ui_size.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE),
                mono_size: self
                    .typography
                    .mono_size
                    .clamp(MIN_FONT_SIZE, MAX_FONT_SIZE),
                line_height: self.typography.line_height.clamp(1.0, 2.5),
            },
        })
    }

    pub fn color_fields(&self) -> Vec<(String, &str)> {
        let mut fields = vec![
            ("surfaces.bg".into(), self.surfaces.bg.as_str()),
            (
                "surfaces.bg_elevated".into(),
                self.surfaces.bg_elevated.as_str(),
            ),
            (
                "surfaces.bg_overlay".into(),
                self.surfaces.bg_overlay.as_str(),
            ),
            ("surfaces.bg_hover".into(), self.surfaces.bg_hover.as_str()),
            (
                "surfaces.bg_active".into(),
                self.surfaces.bg_active.as_str(),
            ),
            ("surfaces.bg_input".into(), self.surfaces.bg_input.as_str()),
            ("borders.border".into(), self.borders.border.as_str()),
            (
                "borders.border_strong".into(),
                self.borders.border_strong.as_str(),
            ),
            (
                "borders.focus_ring".into(),
                self.borders.focus_ring.as_str(),
            ),
            ("text.text".into(), self.text.text.as_str()),
            ("text.text_muted".into(), self.text.text_muted.as_str()),
            (
                "text.text_disabled".into(),
                self.text.text_disabled.as_str(),
            ),
            ("text.text_inverse".into(), self.text.text_inverse.as_str()),
            ("accent.accent".into(), self.accent.accent.as_str()),
            (
                "accent.accent_hover".into(),
                self.accent.accent_hover.as_str(),
            ),
            (
                "accent.accent_soft".into(),
                self.accent.accent_soft.as_str(),
            ),
            ("semantic.success".into(), self.semantic.success.as_str()),
            ("semantic.warning".into(), self.semantic.warning.as_str()),
            ("semantic.error".into(), self.semantic.error.as_str()),
            ("semantic.info".into(), self.semantic.info.as_str()),
            ("semantic.dirty".into(), self.semantic.dirty.as_str()),
            ("semantic.modified".into(), self.semantic.modified.as_str()),
            ("terminal.term_bg".into(), self.terminal.term_bg.as_str()),
            ("terminal.term_fg".into(), self.terminal.term_fg.as_str()),
            (
                "terminal.term_cursor".into(),
                self.terminal.term_cursor.as_str(),
            ),
            (
                "terminal.term_selection".into(),
                self.terminal.term_selection.as_str(),
            ),
            ("syntax.keyword".into(), self.syntax.keyword.as_str()),
            ("syntax.string".into(), self.syntax.string.as_str()),
            ("syntax.number".into(), self.syntax.number.as_str()),
            ("syntax.comment".into(), self.syntax.comment.as_str()),
            ("syntax.function".into(), self.syntax.function.as_str()),
            ("syntax.type".into(), self.syntax.ty.as_str()),
            ("syntax.operator".into(), self.syntax.operator.as_str()),
            (
                "syntax.punctuation".into(),
                self.syntax.punctuation.as_str(),
            ),
        ];
        for (name, color) in self.terminal.ansi.entries() {
            fields.push((format!("terminal.ansi.{name}"), color));
        }
        fields
    }

    pub fn neema_black() -> Self {
        Self {
            surfaces: SurfaceTokens {
                bg: "#000000".into(),
                bg_elevated: "#0a0a0a".into(),
                bg_overlay: "#111111".into(),
                bg_hover: "#1a1a1a".into(),
                bg_active: "#1f1f1f".into(),
                bg_input: "#0b0b0b".into(),
            },
            borders: BorderTokens {
                border: "#1f1f1f".into(),
                border_strong: "#333333".into(),
                focus_ring: "#facc15".into(),
            },
            text: TextTokens {
                text: "#d4d4d4".into(),
                text_muted: "#9d9d9d".into(),
                text_disabled: "#6a6a6a".into(),
                text_inverse: "#ffffff".into(),
            },
            accent: AccentTokens {
                accent: "#3fae8a".into(),
                accent_hover: "#6fe0b0".into(),
                accent_soft: "#08110d".into(),
            },
            semantic: SemanticTokens {
                success: "#89d185".into(),
                warning: "#cca700".into(),
                error: "#f14c4c".into(),
                info: "#3794ff".into(),
                dirty: "#f14c4c".into(),
                modified: "#e7b96a".into(),
            },
            terminal: TerminalTokens {
                term_bg: "#000000".into(),
                term_fg: "#d4d4d4".into(),
                term_cursor: "#facc15".into(),
                term_selection: "#264f78".into(),
                ansi: AnsiPalette {
                    black: "#000000".into(),
                    red: "#cd3131".into(),
                    green: "#0dbc79".into(),
                    yellow: "#e5e510".into(),
                    blue: "#2472c8".into(),
                    magenta: "#bc3fbc".into(),
                    cyan: "#11a8cd".into(),
                    white: "#e5e5e5".into(),
                    bright_black: "#666666".into(),
                    bright_red: "#f14c4c".into(),
                    bright_green: "#23d18b".into(),
                    bright_yellow: "#f5f543".into(),
                    bright_blue: "#3b8eea".into(),
                    bright_magenta: "#d670d6".into(),
                    bright_cyan: "#29b8db".into(),
                    bright_white: "#e5e5e5".into(),
                },
            },
            syntax: SyntaxTokens {
                keyword: "#569cd6".into(),
                string: "#ce9178".into(),
                number: "#b5cea8".into(),
                comment: "#6a9955".into(),
                function: "#dcdcaa".into(),
                ty: "#4ec9b0".into(),
                operator: "#c586c0".into(),
                punctuation: "#d4d4d4".into(),
            },
            effects: EffectTokens {
                shadow_sm: "0 1px 2px rgba(0, 0, 0, 0.35)".into(),
                shadow_md: "0 4px 12px rgba(0, 0, 0, 0.35)".into(),
                shadow_lg: "0 8px 32px rgba(0, 0, 0, 0.45)".into(),
                blur_surface: false,
                transparency: 0.0,
                corner_radius: DEFAULT_CORNER_RADIUS,
                border_opacity: 1.0,
            },
            typography: TypographyTokens {
                ui_font: "Oxanium".into(),
                mono_font:
                    "\"SFMono-Regular\", \"SF Mono\", \"JetBrains Mono\", Menlo, Monaco, Consolas, monospace"
                        .into(),
                ui_size: 13,
                mono_size: 13,
                line_height: 1.5,
            },
        }
    }

    pub fn neema_midnight() -> Self {
        let mut theme = Self::neema_black();
        theme.surfaces = SurfaceTokens {
            bg: "#060a14".into(),
            bg_elevated: "#0b1220".into(),
            bg_overlay: "#101a2e".into(),
            bg_hover: "#15223a".into(),
            bg_active: "#1b2b47".into(),
            bg_input: "#080e1a".into(),
        };
        theme.borders = BorderTokens {
            border: "#1a2a45".into(),
            border_strong: "#2c4166".into(),
            focus_ring: "#5aa9ff".into(),
        };
        theme.text = TextTokens {
            text: "#dbe6f5".into(),
            text_muted: "#95a7c2".into(),
            text_disabled: "#5f718c".into(),
            text_inverse: "#ffffff".into(),
        };
        theme.accent = AccentTokens {
            accent: "#4aa3ff".into(),
            accent_hover: "#7cc0ff".into(),
            accent_soft: "#07182e".into(),
        };
        theme.semantic.info = "#7cc0ff".into();
        theme.terminal.term_bg = "#060a14".into();
        theme.terminal.term_fg = "#dbe6f5".into();
        theme.terminal.term_cursor = "#7cc0ff".into();
        theme.terminal.term_selection = "#1f3b66".into();
        theme.syntax.keyword = "#7cc0ff".into();
        theme.syntax.function = "#e8d48a".into();
        theme.syntax.comment = "#6b8a72".into();
        theme.typography.mono_font = theme.typography.ui_font.clone();
        theme
    }

    pub fn neema_solar() -> Self {
        let mut theme = Self::neema_black();
        theme.surfaces = SurfaceTokens {
            bg: "#120f0b".into(),
            bg_elevated: "#1a1510".into(),
            bg_overlay: "#221b14".into(),
            bg_hover: "#2c2218".into(),
            bg_active: "#382b1d".into(),
            bg_input: "#17120d".into(),
        };
        theme.borders = BorderTokens {
            border: "#3a2c1e".into(),
            border_strong: "#5a452f".into(),
            focus_ring: "#e0a23c".into(),
        };
        theme.text = TextTokens {
            text: "#f0e4d2".into(),
            text_muted: "#bda98e".into(),
            text_disabled: "#7c6b56".into(),
            text_inverse: "#1a1208".into(),
        };
        theme.accent = AccentTokens {
            accent: "#e0a23c".into(),
            accent_hover: "#f2ba5f".into(),
            accent_soft: "#2a1c0d".into(),
        };
        theme.semantic.modified = "#e0a23c".into();
        theme.terminal.term_bg = "#120f0b".into();
        theme.terminal.term_fg = "#f0e4d2".into();
        theme.terminal.term_cursor = "#e0a23c".into();
        theme.terminal.term_selection = "#5a3b17".into();
        theme.syntax.keyword = "#e0a23c".into();
        theme.syntax.string = "#c9a87c".into();
        theme.syntax.function = "#f2d38b".into();
        theme.typography.mono_font = theme.typography.ui_font.clone();
        theme
    }

    pub fn neema_light() -> Self {
        let mut theme = Self::neema_black();
        theme.surfaces = SurfaceTokens {
            bg: "#f4f1e8".into(),
            bg_elevated: "#ebe6da".into(),
            bg_overlay: "#ffffff".into(),
            bg_hover: "#e2dccf".into(),
            bg_active: "#d8d1c1".into(),
            bg_input: "#fbf9f4".into(),
        };
        theme.borders = BorderTokens {
            border: "#d5cec0".into(),
            border_strong: "#b2a895".into(),
            focus_ring: "#2f7d63".into(),
        };
        theme.text = TextTokens {
            text: "#1c1a16".into(),
            text_muted: "#5d574d".into(),
            text_disabled: "#928a7d".into(),
            text_inverse: "#ffffff".into(),
        };
        theme.accent = AccentTokens {
            accent: "#2f7d63".into(),
            accent_hover: "#246651".into(),
            accent_soft: "#dcece5".into(),
        };
        theme.semantic = SemanticTokens {
            success: "#2f7d63".into(),
            warning: "#9a7300".into(),
            error: "#b42318".into(),
            info: "#1e5bb8".into(),
            dirty: "#b42318".into(),
            modified: "#9a6000".into(),
        };
        theme.terminal.term_bg = "#fbf9f4".into();
        theme.terminal.term_fg = "#1c1a16".into();
        theme.terminal.term_cursor = "#2f7d63".into();
        theme.terminal.term_selection = "#cfe4db".into();
        theme.syntax = SyntaxTokens {
            keyword: "#0b5cad".into(),
            string: "#9a4c1f".into(),
            number: "#4a6b1a".into(),
            comment: "#5d7a52".into(),
            function: "#7a4b00".into(),
            ty: "#006b6b".into(),
            operator: "#8a2f6b".into(),
            punctuation: "#1c1a16".into(),
        };
        theme.typography.mono_font = theme.typography.ui_font.clone();
        theme
    }

    #[allow(clippy::too_many_arguments)]
    fn palette_theme(
        surfaces: [&str; 6],
        borders: [&str; 3],
        text: [&str; 4],
        accent: [&str; 3],
        semantic: [&str; 6],
        terminal: [&str; 4],
        syntax: [&str; 8],
    ) -> Self {
        let mut theme = Self::neema_black();
        theme.surfaces = SurfaceTokens {
            bg: surfaces[0].into(),
            bg_elevated: surfaces[1].into(),
            bg_overlay: surfaces[2].into(),
            bg_hover: surfaces[3].into(),
            bg_active: surfaces[4].into(),
            bg_input: surfaces[5].into(),
        };
        theme.borders = BorderTokens {
            border: borders[0].into(),
            border_strong: borders[1].into(),
            focus_ring: borders[2].into(),
        };
        theme.text = TextTokens {
            text: text[0].into(),
            text_muted: text[1].into(),
            text_disabled: text[2].into(),
            text_inverse: text[3].into(),
        };
        theme.accent = AccentTokens {
            accent: accent[0].into(),
            accent_hover: accent[1].into(),
            accent_soft: accent[2].into(),
        };
        theme.semantic = SemanticTokens {
            success: semantic[0].into(),
            warning: semantic[1].into(),
            error: semantic[2].into(),
            info: semantic[3].into(),
            dirty: semantic[4].into(),
            modified: semantic[5].into(),
        };
        theme.terminal.term_bg = terminal[0].into();
        theme.terminal.term_fg = terminal[1].into();
        theme.terminal.term_cursor = terminal[2].into();
        theme.terminal.term_selection = terminal[3].into();
        theme.syntax = SyntaxTokens {
            keyword: syntax[0].into(),
            string: syntax[1].into(),
            number: syntax[2].into(),
            comment: syntax[3].into(),
            function: syntax[4].into(),
            ty: syntax[5].into(),
            operator: syntax[6].into(),
            punctuation: syntax[7].into(),
        };
        theme
    }

    fn light_ansi(&mut self) {
        self.terminal.ansi = AnsiPalette {
            black: "#000000".into(),
            red: "#cd3131".into(),
            green: "#00bc00".into(),
            yellow: "#949800".into(),
            blue: "#0451a5".into(),
            magenta: "#bc05bc".into(),
            cyan: "#0598bc".into(),
            white: "#555555".into(),
            bright_black: "#666666".into(),
            bright_red: "#cd3131".into(),
            bright_green: "#14ce14".into(),
            bright_yellow: "#b5ba00".into(),
            bright_blue: "#0451a5".into(),
            bright_magenta: "#bc05bc".into(),
            bright_cyan: "#0598bc".into(),
            bright_white: "#a5a5a5".into(),
        };
    }

    pub fn dark_plus() -> Self {
        Self::palette_theme(
            [
                "#1e1e1e", "#252526", "#333333", "#2a2d2e", "#37373d", "#3c3c3c",
            ],
            ["#3c3c3c", "#474747", "#007fd4"],
            ["#cccccc", "#9d9d9d", "#6b6b6b", "#ffffff"],
            ["#007acc", "#1f8ad2", "#264f78"],
            [
                "#89d185", "#cca700", "#f14c4c", "#3794ff", "#f14c4c", "#e7b96a",
            ],
            ["#1e1e1e", "#cccccc", "#ffffff", "#264f78"],
            [
                "#569cd6", "#ce9178", "#b5cea8", "#6a9955", "#dcdcaa", "#4ec9b0", "#d4d4d4",
                "#d4d4d4",
            ],
        )
    }

    pub fn dark_modern() -> Self {
        let mut theme = Self::dark_plus();
        theme.surfaces = SurfaceTokens {
            bg: "#1f1f1f".into(),
            bg_elevated: "#181818".into(),
            bg_overlay: "#252526".into(),
            bg_hover: "#2a2d2e".into(),
            bg_active: "#37373d".into(),
            bg_input: "#313131".into(),
        };
        theme.borders = BorderTokens {
            border: "#2b2b2b".into(),
            border_strong: "#3c3c3c".into(),
            focus_ring: "#0078d4".into(),
        };
        theme.accent = AccentTokens {
            accent: "#0078d4".into(),
            accent_hover: "#1f8ad2".into(),
            accent_soft: "#04395e".into(),
        };
        theme
    }

    pub fn light_plus() -> Self {
        let mut theme = Self::palette_theme(
            [
                "#ffffff", "#f3f3f3", "#ececec", "#e8e8e8", "#e4e6f1", "#ffffff",
            ],
            ["#e5e5e5", "#c8c8c8", "#0090f1"],
            ["#333333", "#717171", "#a0a0a0", "#ffffff"],
            ["#007acc", "#0062a3", "#e7f3ff"],
            [
                "#388a34", "#bf8803", "#e51400", "#1a85ff", "#e51400", "#895503",
            ],
            ["#ffffff", "#333333", "#000000", "#add6ff"],
            [
                "#0000ff", "#a31515", "#098658", "#008000", "#795e26", "#267f99", "#000000",
                "#000000",
            ],
        );
        theme.light_ansi();
        theme
    }

    pub fn light_modern() -> Self {
        let mut theme = Self::light_plus();
        theme.surfaces = SurfaceTokens {
            bg: "#ffffff".into(),
            bg_elevated: "#f8f8f8".into(),
            bg_overlay: "#f3f3f3".into(),
            bg_hover: "#e8e8e8".into(),
            bg_active: "#e4e6f1".into(),
            bg_input: "#ffffff".into(),
        };
        theme.borders = BorderTokens {
            border: "#e5e5e5".into(),
            border_strong: "#cecece".into(),
            focus_ring: "#005fb8".into(),
        };
        theme.text = TextTokens {
            text: "#3b3b3b".into(),
            text_muted: "#616161".into(),
            text_disabled: "#a0a0a0".into(),
            text_inverse: "#ffffff".into(),
        };
        theme.accent = AccentTokens {
            accent: "#005fb8".into(),
            accent_hover: "#0258a8".into(),
            accent_soft: "#e7f3ff".into(),
        };
        theme
    }

    pub fn dark_visual_studio() -> Self {
        Self::palette_theme(
            [
                "#1e1e1e", "#2d2d30", "#252526", "#3e3e42", "#3e3e42", "#333337",
            ],
            ["#3f3f46", "#555555", "#007acc"],
            ["#ffffff", "#d4d4d4", "#a0a0a0", "#1e1e1e"],
            ["#007acc", "#1f8ad2", "#264f78"],
            [
                "#89d185", "#cca700", "#f14c4c", "#3794ff", "#f14c4c", "#e7b96a",
            ],
            ["#1e1e1e", "#ffffff", "#ffffff", "#264f78"],
            [
                "#569cd6", "#d69d85", "#b8d7a3", "#57a64a", "#dcdcaa", "#4ec9b0", "#d4d4d4",
                "#d4d4d4",
            ],
        )
    }

    pub fn light_visual_studio() -> Self {
        let mut theme = Self::palette_theme(
            [
                "#ffffff", "#f6f6f6", "#eeeeee", "#e8e8e8", "#e4e6f1", "#ffffff",
            ],
            ["#e0e0e0", "#c8c8c8", "#007acc"],
            ["#000000", "#555555", "#a0a0a0", "#ffffff"],
            ["#007acc", "#0062a3", "#e7f3ff"],
            [
                "#388a34", "#bf8803", "#e51400", "#1a85ff", "#e51400", "#895503",
            ],
            ["#ffffff", "#000000", "#000000", "#add6ff"],
            [
                "#0000ff", "#a31515", "#098658", "#008000", "#795e26", "#267f99", "#000000",
                "#000000",
            ],
        );
        theme.light_ansi();
        theme
    }

    pub fn dark_high_contrast() -> Self {
        let mut theme = Self::palette_theme(
            [
                "#000000", "#0a0a0a", "#1a1a1a", "#222222", "#333333", "#111111",
            ],
            ["#6fc3df", "#858585", "#f38518"],
            ["#ffffff", "#d4d4d4", "#858585", "#000000"],
            ["#6fc3df", "#9edbf0", "#1a3d4a"],
            [
                "#89d185", "#cca700", "#f14c4c", "#3794ff", "#f14c4c", "#e7b96a",
            ],
            ["#000000", "#ffffff", "#ffffff", "#264f78"],
            [
                "#569cd6", "#ce9178", "#b5cea8", "#6a9955", "#dcdcaa", "#4ec9b0", "#d4d4d4",
                "#d4d4d4",
            ],
        );
        theme.borders.focus_ring = "#f38518".into();
        theme
    }

    pub fn light_high_contrast() -> Self {
        let mut theme = Self::palette_theme(
            [
                "#ffffff", "#f8f8f8", "#f2f2f2", "#e8e8e8", "#e4e6f1", "#ffffff",
            ],
            ["#0f4a85", "#292929", "#0f4a85"],
            ["#292929", "#555555", "#8a8a8a", "#ffffff"],
            ["#0f4a85", "#0b3a6a", "#e7f3ff"],
            [
                "#0f7b0f", "#855f00", "#b5200d", "#1a5fb4", "#b5200d", "#855f00",
            ],
            ["#ffffff", "#292929", "#000000", "#add6ff"],
            [
                "#0000ff", "#a31515", "#098658", "#008000", "#795e26", "#267f99", "#000000",
                "#000000",
            ],
        );
        theme.light_ansi();
        theme
    }

    pub fn monokai() -> Self {
        Self::palette_theme(
            [
                "#272822", "#2e2e2a", "#3e3d32", "#3e3d32", "#49483e", "#272822",
            ],
            ["#464741", "#75715e", "#f8f8f0"],
            ["#f8f8f2", "#a59f85", "#75715e", "#272822"],
            ["#a6e22e", "#c4e971", "#2f3a1f"],
            [
                "#a6e22e", "#e6db74", "#f92672", "#66d9ef", "#f92672", "#e6db74",
            ],
            ["#272822", "#f8f8f2", "#f8f8f0", "#49483e"],
            [
                "#f92672", "#e6db74", "#ae81ff", "#75715e", "#a6e22e", "#66d9ef", "#f92672",
                "#f8f8f2",
            ],
        )
    }

    pub fn monokai_dimmed() -> Self {
        let mut theme = Self::monokai();
        theme.surfaces = SurfaceTokens {
            bg: "#1e1f1c".into(),
            bg_elevated: "#272822".into(),
            bg_overlay: "#2e2e2a".into(),
            bg_hover: "#3e3d32".into(),
            bg_active: "#49483e".into(),
            bg_input: "#1e1f1c".into(),
        };
        theme.text.text = "#c5c5b5".into();
        theme.text.text_muted = "#8f8f7f".into();
        theme.text.text_inverse = "#1e1f1c".into();
        theme
    }

    pub fn abyss() -> Self {
        Self::palette_theme(
            [
                "#000c18", "#001225", "#071c33", "#0c2946", "#123457", "#001020",
            ],
            ["#12345a", "#245080", "#ffcc66"],
            ["#c3d7ee", "#6688bb", "#3d5a8a", "#000c18"],
            ["#2f8fd8", "#55a7e6", "#0c2946"],
            [
                "#22aa44", "#d4a05a", "#d9534f", "#33ccff", "#d9534f", "#ffdd66",
            ],
            ["#000c18", "#c3d7ee", "#ffcc66", "#12345a"],
            [
                "#4a9eff", "#22aa44", "#d4a05a", "#384887", "#ffdd66", "#33ccff", "#cccccc",
                "#cccccc",
            ],
        )
    }

    pub fn kimbie_dark() -> Self {
        Self::palette_theme(
            [
                "#221a0f", "#362712", "#3e2d16", "#4a361b", "#57401f", "#2c2113",
            ],
            ["#5e4523", "#84613d", "#d3af86"],
            ["#d3af86", "#a58b6f", "#7a6248", "#221a0f"],
            ["#f79a32", "#ffb85c", "#3b2a12"],
            [
                "#889b4a", "#f79a32", "#dc3958", "#7e602c", "#dc3958", "#f79a32",
            ],
            ["#221a0f", "#d3af86", "#d3af86", "#57401f"],
            [
                "#dc3958", "#889b4a", "#f79a32", "#a57a4c", "#f06431", "#7e602c", "#d3af86",
                "#d3af86",
            ],
        )
    }

    pub fn quiet_light() -> Self {
        let mut theme = Self::palette_theme(
            [
                "#f5f5f5", "#e9e9e9", "#e0e0e0", "#e8e8e8", "#e4e6f1", "#ffffff",
            ],
            ["#d8d8d8", "#b8b8b8", "#705697"],
            ["#333333", "#777777", "#a0a0a0", "#ffffff"],
            ["#705697", "#5b4580", "#ebe4f5"],
            [
                "#50a14f", "#c18401", "#e45649", "#4078f2", "#e45649", "#986801",
            ],
            ["#f5f5f5", "#333333", "#333333", "#cfe3ff"],
            [
                "#a626a4", "#50a14f", "#986801", "#a0a1a7", "#4078f2", "#c18401", "#0184bc",
                "#383a42",
            ],
        );
        theme.light_ansi();
        theme
    }

    pub fn red() -> Self {
        Self::palette_theme(
            [
                "#390000", "#3f0000", "#4a0000", "#580000", "#670000", "#330000",
            ],
            ["#6b0000", "#a00000", "#ff9d9d"],
            ["#f8f8f8", "#c9a0a0", "#8a5a5a", "#390000"],
            ["#ff6b6b", "#ff8c8c", "#5b0b0b"],
            [
                "#71be6b", "#e0c285", "#ff6b6b", "#6fb3d2", "#ff6b6b", "#e0c285",
            ],
            ["#390000", "#f8f8f8", "#ff9d9d", "#570000"],
            [
                "#ff9d9d", "#ffb86c", "#ffe48c", "#a77a7a", "#ffe48c", "#ff9d9d", "#f8f8f8",
                "#f8f8f8",
            ],
        )
    }

    pub fn solarized_dark() -> Self {
        Self::palette_theme(
            [
                "#002b36", "#073642", "#0a3f4c", "#0f4a58", "#155664", "#002b36",
            ],
            ["#0f4a58", "#586e75", "#b58900"],
            ["#839496", "#657b83", "#4f636b", "#002b36"],
            ["#268bd2", "#4aa3e0", "#073642"],
            [
                "#859900", "#b58900", "#dc322f", "#268bd2", "#dc322f", "#b58900",
            ],
            ["#002b36", "#839496", "#93a1a1", "#073642"],
            [
                "#859900", "#2aa198", "#d33682", "#586e75", "#268bd2", "#b58900", "#859900",
                "#839496",
            ],
        )
    }

    pub fn solarized_light() -> Self {
        let mut theme = Self::palette_theme(
            [
                "#fdf6e3", "#eee8d5", "#e6dfc8", "#ddd6bf", "#d3ccb4", "#fdf6e3",
            ],
            ["#d5ceb8", "#93a1a1", "#b58900"],
            ["#657b83", "#839496", "#a9b0a8", "#fdf6e3"],
            ["#268bd2", "#4aa3e0", "#e8f0d8"],
            [
                "#859900", "#b58900", "#dc322f", "#268bd2", "#dc322f", "#b58900",
            ],
            ["#fdf6e3", "#657b83", "#586e75", "#eee8d5"],
            [
                "#859900", "#2aa198", "#d33682", "#93a1a1", "#268bd2", "#b58900", "#859900",
                "#657b83",
            ],
        );
        theme.light_ansi();
        theme
    }

    pub fn tomorrow_night_blue() -> Self {
        Self::palette_theme(
            [
                "#002451", "#00346e", "#003f88", "#00448f", "#0050a8", "#001c3d",
            ],
            ["#003f7f", "#0060c0", "#ffc58f"],
            ["#ffffff", "#a5b4cf", "#7a8fb5", "#002451"],
            ["#99ffff", "#b8ffff", "#003f88"],
            [
                "#d1f1a9", "#ffc58f", "#ff9da4", "#bbdaff", "#ff9da4", "#ffc58f",
            ],
            ["#002451", "#ffffff", "#ffc58f", "#003f88"],
            [
                "#ffeead", "#d1f1a9", "#ffc58f", "#7285b7", "#ffe4b5", "#99ffff", "#ffffff",
                "#ffffff",
            ],
        )
    }

    pub fn builtin(name: &str) -> Option<Self> {
        crate::nvchad_themes::builtin(name).or_else(|| match name {
            "Neema Black" => Some(Self::neema_black()),
            "Neema Midnight" => Some(Self::neema_midnight()),
            "Neema Solar" => Some(Self::neema_solar()),
            "Neema Light" => Some(Self::neema_light()),
            "Dark+ (default dark)" => Some(Self::dark_plus()),
            "Dark Modern" => Some(Self::dark_modern()),
            "Light+ (default light)" => Some(Self::light_plus()),
            "Light Modern" => Some(Self::light_modern()),
            "Dark (Visual Studio)" => Some(Self::dark_visual_studio()),
            "Light (Visual Studio)" => Some(Self::light_visual_studio()),
            "Dark High Contrast" => Some(Self::dark_high_contrast()),
            "Light High Contrast" => Some(Self::light_high_contrast()),
            "Monokai" => Some(Self::monokai()),
            "Monokai Dimmed" => Some(Self::monokai_dimmed()),
            "Abyss" => Some(Self::abyss()),
            "Kimbie Dark" => Some(Self::kimbie_dark()),
            "Quiet Light" => Some(Self::quiet_light()),
            "Red" => Some(Self::red()),
            "Solarized Dark" => Some(Self::solarized_dark()),
            "Solarized Light" => Some(Self::solarized_light()),
            "Tomorrow Night Blue" => Some(Self::tomorrow_night_blue()),
            _ => None,
        })
    }

    pub fn builtin_names() -> Vec<&'static str> {
        let mut names = crate::nvchad_themes::names();
        names.extend([
            "Neema Black",
            "Neema Midnight",
            "Neema Solar",
            "Neema Light",
            "Dark+ (default dark)",
            "Dark Modern",
            "Light+ (default light)",
            "Light Modern",
            "Dark (Visual Studio)",
            "Light (Visual Studio)",
            "Dark High Contrast",
            "Light High Contrast",
            "Monokai",
            "Monokai Dimmed",
            "Abyss",
            "Kimbie Dark",
            "Quiet Light",
            "Red",
            "Solarized Dark",
            "Solarized Light",
            "Tomorrow Night Blue",
        ]);
        names
    }

    pub fn collection(name: &str) -> &'static str {
        if crate::nvchad_themes::contains(name) {
            "NvChad"
        } else if matches!(
            name,
            "Neema Black" | "Neema Midnight" | "Neema Solar" | "Neema Light"
        ) {
            "Neema"
        } else {
            "VS Code"
        }
    }
}

impl Default for ThemeTokens {
    fn default() -> Self {
        Self::builtin("Catppuccin").expect("Catppuccin is a built-in theme")
    }
}

pub fn is_valid_color(value: &str) -> bool {
    let bytes = value.as_bytes();
    match bytes.len() {
        4 | 7 | 9 => bytes[0] == b'#' && bytes[1..].iter().all(|byte| byte.is_ascii_hexdigit()),
        _ => false,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WallpaperFit {
    Cover,
    Contain,
    Stretch,
    Center,
    Tile,
}

impl WallpaperFit {
    pub fn label(self) -> &'static str {
        match self {
            Self::Cover => "Cover",
            Self::Contain => "Contain",
            Self::Stretch => "Stretch",
            Self::Center => "Center",
            Self::Tile => "Tile",
        }
    }

    pub fn css_size(self) -> &'static str {
        match self {
            Self::Cover => "cover",
            Self::Contain => "contain",
            Self::Stretch => "100% 100%",
            Self::Center | Self::Tile => "auto",
        }
    }

    pub fn css_repeat(self) -> &'static str {
        match self {
            Self::Tile => "repeat",
            _ => "no-repeat",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WallpaperSettings {
    pub enabled: bool,
    pub fit: WallpaperFit,
    pub dim: f32,
    pub blur: f32,
    pub panel_opacity: f32,
}

impl Default for WallpaperSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            fit: WallpaperFit::Cover,
            dim: DEFAULT_WALLPAPER_DIM,
            blur: DEFAULT_WALLPAPER_BLUR,
            panel_opacity: DEFAULT_WALLPAPER_PANEL_OPACITY,
        }
    }
}

impl WallpaperSettings {
    pub fn clamped(&self) -> Result<Self, String> {
        if !self.dim.is_finite() || !self.blur.is_finite() || !self.panel_opacity.is_finite() {
            return Err("wallpaper opacity, blur and dim must be finite".into());
        }
        Ok(Self {
            enabled: self.enabled,
            fit: self.fit,
            dim: self.dim.clamp(0.0, MAX_WALLPAPER_DIM),
            blur: self.blur.clamp(0.0, MAX_WALLPAPER_BLUR),
            panel_opacity: self
                .panel_opacity
                .clamp(MIN_WALLPAPER_PANEL_OPACITY, MAX_WALLPAPER_PANEL_OPACITY),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkbenchLayout {
    pub regions: BTreeMap<RegionId, RegionConfig>,
    pub global: LayoutGlobal,
    pub theme: ThemeTokens,
    #[serde(default = "default_profile_name")]
    pub active_profile: String,
    #[serde(default = "default_theme_name")]
    pub theme_name: String,
    #[serde(default)]
    pub wallpaper: WallpaperSettings,
}

fn default_profile_name() -> String {
    "Default".into()
}

fn default_theme_name() -> String {
    "Catppuccin".into()
}

impl Default for WorkbenchLayout {
    fn default() -> Self {
        let mut regions = BTreeMap::new();
        for region in RegionId::ALL {
            regions.insert(region, RegionConfig::default_for(region));
        }
        Self {
            regions,
            global: LayoutGlobal::default(),
            theme: ThemeTokens::default(),
            active_profile: default_profile_name(),
            theme_name: default_theme_name(),
            wallpaper: WallpaperSettings::default(),
        }
    }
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

/// Clamp the explorer width into its allowed range.
pub fn clamp_sidebar_width(width: f64) -> f64 {
    if !width.is_finite() {
        return SIDEBAR_WIDTH_DEFAULT;
    }
    width.clamp(SIDEBAR_WIDTH_MIN, SIDEBAR_WIDTH_MAX)
}

/// Clamp the bottom panel height into its allowed range for the viewport.
pub fn clamp_panel_height(height: f64, viewport_height: f64) -> f64 {
    let max = panel_max_height(viewport_height);
    if !height.is_finite() {
        return PANEL_HEIGHT_DEFAULT.clamp(PANEL_HEIGHT_MIN, max);
    }
    height.clamp(PANEL_HEIGHT_MIN, max)
}

fn valid_viewport(value: f64, fallback: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        fallback
    }
}

pub fn clamp_region_rect(
    region: RegionId,
    rect: Rect,
    min_size: Size,
    max_size: Option<Size>,
    viewport_width: f64,
    viewport_height: f64,
) -> Rect {
    let viewport_width = valid_viewport(viewport_width, FALLBACK_VIEWPORT_WIDTH);
    let viewport_height = valid_viewport(viewport_height, FALLBACK_VIEWPORT_HEIGHT);
    let fallback = default_region_rect(region);
    let safe_rect = if [rect.x, rect.y, rect.width, rect.height]
        .iter()
        .all(|value| value.is_finite())
    {
        rect
    } else {
        fallback
    };
    let min_width = min_size.width.max(1.0);
    let min_height = min_size.height.max(1.0);
    let max_width = max_size
        .map(|size| size.width.max(min_width))
        .unwrap_or(viewport_width)
        .min(viewport_width);
    let max_height = max_size
        .map(|size| size.height.max(min_height))
        .unwrap_or(viewport_height)
        .min(viewport_height);

    let mut width = safe_rect.width.clamp(min_width.min(max_width), max_width);
    let mut height = safe_rect
        .height
        .clamp(min_height.min(max_height), max_height);

    match region {
        RegionId::Explorer => {
            width = clamp_sidebar_width(width).min(max_width.max(SIDEBAR_WIDTH_MIN));
            width = width.min(viewport_width);
        }
        RegionId::BottomPanel => {
            height = height
                .min(panel_max_height(viewport_height))
                .min(viewport_height);
        }
        _ => {}
    }

    let max_x = (viewport_width - width).max(0.0);
    let max_y = (viewport_height - height).max(0.0);
    let x = if safe_rect.x.is_finite() {
        safe_rect.x.clamp(0.0, max_x)
    } else {
        0.0
    };
    let y = if safe_rect.y.is_finite() {
        safe_rect.y.clamp(0.0, max_y)
    } else {
        0.0
    };
    Rect::new(x, y, width, height)
}

impl WorkbenchLayout {
    pub fn clamped(&self, viewport_width: f64, viewport_height: f64) -> Result<Self, String> {
        let mut next = self.clone();
        next.global = self.global.clamped()?;
        next.theme = self.theme.validate()?;
        next.wallpaper = self.wallpaper.clamped()?;
        for region in RegionId::ALL {
            let mut config = next
                .regions
                .remove(&region)
                .unwrap_or_else(|| RegionConfig::default_for(region));
            if config.floating || config.dock == DockSide::Float {
                config.floating = true;
                config.dock = DockSide::Float;
            }
            if !config.min_size.width.is_finite()
                || !config.min_size.height.is_finite()
                || config
                    .max_size
                    .is_some_and(|max| !max.width.is_finite() || !max.height.is_finite())
            {
                return Err(format!("region {} has non-finite bounds", region.label()));
            }
            config.rect = clamp_region_rect(
                region,
                config.rect,
                config.min_size,
                config.max_size,
                viewport_width,
                viewport_height,
            );
            if region == RegionId::StatusBar {
                config.rect.height = next.global_css_status_height();
            }
            next.regions.insert(region, config);
        }
        Ok(next)
    }

    fn global_css_status_height(&self) -> f64 {
        f64::from(self.global.density.status_height())
    }

    pub fn region(&self, id: RegionId) -> RegionConfig {
        self.regions
            .get(&id)
            .copied()
            .unwrap_or_else(|| RegionConfig::default_for(id))
    }

    pub fn region_mut(&mut self, id: RegionId) -> &mut RegionConfig {
        self.regions
            .entry(id)
            .or_insert_with(|| RegionConfig::default_for(id))
    }

    pub fn sidebar_width(&self) -> f64 {
        self.region(RegionId::Explorer).rect.width
    }

    pub fn panel_height(&self) -> f64 {
        self.region(RegionId::BottomPanel).rect.height
    }

    pub fn visible(&self, id: RegionId) -> bool {
        self.region(id).visible
    }

    pub fn floating(&self, id: RegionId) -> bool {
        self.region(id).floating
    }

    pub fn dock(&self, id: RegionId) -> DockSide {
        self.region(id).dock
    }

    pub fn focus_profile() -> Self {
        let mut layout = Self {
            active_profile: "Focus".into(),
            ..Self::default()
        };
        layout.region_mut(RegionId::Explorer).visible = false;
        layout.region_mut(RegionId::BottomPanel).rect.height = 200.0;
        layout.region_mut(RegionId::BottomPanel).rect.y = 548.0;
        layout
    }

    pub fn wide_profile() -> Self {
        let mut layout = Self {
            active_profile: "Wide".into(),
            ..Self::default()
        };
        layout.region_mut(RegionId::Explorer).rect.width = 420.0;
        layout.region_mut(RegionId::BottomPanel).rect.height = 220.0;
        layout
    }

    pub fn builtin_profile(name: &str) -> Option<Self> {
        match name {
            "Default" => Some(Self::default()),
            "Focus" => Some(Self::focus_profile()),
            "Wide" => Some(Self::wide_profile()),
            _ => None,
        }
    }

    pub fn builtin_profile_names() -> [&'static str; 3] {
        ["Default", "Focus", "Wide"]
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeFile {
    pub version: u32,
    pub name: String,
    pub tokens: ThemeTokens,
}

pub const THEME_FILE_VERSION: u32 = 1;

pub fn parse_theme_file(input: &str) -> Result<ThemeFile, String> {
    let file: ThemeFile = serde_json::from_str(input).map_err(|error| error.to_string())?;
    if file.version != THEME_FILE_VERSION {
        return Err("unsupported theme version".into());
    }
    if file.name.trim().is_empty() {
        return Err("theme name is required".into());
    }
    let tokens = file.tokens.validate()?;
    Ok(ThemeFile {
        version: file.version,
        name: file.name,
        tokens,
    })
}

pub fn export_theme_file(name: &str, tokens: &ThemeTokens) -> Result<String, String> {
    serde_json::to_string_pretty(&ThemeFile {
        version: THEME_FILE_VERSION,
        name: name.to_owned(),
        tokens: tokens.clone(),
    })
    .map_err(|error| error.to_string())
}

pub const PROFILE_FILE_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfilesFile {
    pub version: u32,
    pub profiles: BTreeMap<String, WorkbenchLayout>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileFile {
    pub version: u32,
    pub name: String,
    pub layout: WorkbenchLayout,
}

pub fn serialize_workbench_layout(layout: &WorkbenchLayout) -> Result<String, String> {
    serde_json::to_string(layout).map_err(|error| error.to_string())
}

pub fn parse_workbench_layout(input: &str) -> Result<WorkbenchLayout, String> {
    let layout: WorkbenchLayout = serde_json::from_str(input).map_err(|error| error.to_string())?;
    layout.clamped(FALLBACK_VIEWPORT_WIDTH, FALLBACK_VIEWPORT_HEIGHT)
}

pub fn serialize_profiles(profiles: &BTreeMap<String, WorkbenchLayout>) -> Result<String, String> {
    serde_json::to_string(&ProfilesFile {
        version: PROFILE_FILE_VERSION,
        profiles: profiles.clone(),
    })
    .map_err(|error| error.to_string())
}

pub fn parse_profiles(input: &str) -> Result<BTreeMap<String, WorkbenchLayout>, String> {
    let file: ProfilesFile = serde_json::from_str(input).map_err(|error| error.to_string())?;
    if file.version != PROFILE_FILE_VERSION {
        return Err("unsupported profile store version".into());
    }
    let mut profiles = BTreeMap::new();
    for (name, layout) in file.profiles {
        if name.trim().is_empty() {
            return Err("profile name is required".into());
        }
        layout.clamped(FALLBACK_VIEWPORT_WIDTH, FALLBACK_VIEWPORT_HEIGHT)?;
        profiles.insert(name, layout);
    }
    Ok(profiles)
}

pub fn export_profile_file(name: &str, layout: &WorkbenchLayout) -> Result<String, String> {
    serde_json::to_string_pretty(&ProfileFile {
        version: PROFILE_FILE_VERSION,
        name: name.to_owned(),
        layout: layout.clone(),
    })
    .map_err(|error| error.to_string())
}

pub fn parse_profile_file(input: &str) -> Result<ProfileFile, String> {
    let file: ProfileFile = serde_json::from_str(input).map_err(|error| error.to_string())?;
    if file.version != PROFILE_FILE_VERSION {
        return Err("unsupported profile version".into());
    }
    if file.name.trim().is_empty() {
        return Err("profile name is required".into());
    }
    let layout = file
        .layout
        .clamped(FALLBACK_VIEWPORT_WIDTH, FALLBACK_VIEWPORT_HEIGHT)?;
    Ok(ProfileFile {
        version: file.version,
        name: file.name,
        layout,
    })
}

pub fn profile_store_save(
    profiles: &mut BTreeMap<String, WorkbenchLayout>,
    name: &str,
    layout: &WorkbenchLayout,
) -> Result<(), String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("profile name is required".into());
    }
    if WorkbenchLayout::builtin_profile(trimmed).is_some() {
        return Err("cannot overwrite a built-in profile".into());
    }
    profiles.insert(trimmed.to_owned(), layout.clone());
    Ok(())
}

pub fn profile_store_load(
    profiles: &BTreeMap<String, WorkbenchLayout>,
    name: &str,
) -> Option<WorkbenchLayout> {
    WorkbenchLayout::builtin_profile(name).or_else(|| profiles.get(name).cloned())
}

pub fn profile_store_delete(
    profiles: &mut BTreeMap<String, WorkbenchLayout>,
    name: &str,
) -> Result<(), String> {
    if WorkbenchLayout::builtin_profile(name).is_some() {
        return Err("cannot delete a built-in profile".into());
    }
    if profiles.remove(name).is_some() {
        Ok(())
    } else {
        Err("profile not found".into())
    }
}

pub fn list_profiles_with(profiles: &BTreeMap<String, WorkbenchLayout>) -> Vec<String> {
    let mut names: Vec<String> = WorkbenchLayout::builtin_profile_names()
        .into_iter()
        .map(str::to_owned)
        .collect();
    for name in profiles.keys() {
        if !names.contains(name) {
            names.push(name.clone());
        }
    }
    names
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropTarget {
    Left,
    Right,
    Bottom,
    Float,
}

impl DropTarget {
    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "Dock left",
            Self::Right => "Dock right",
            Self::Bottom => "Dock bottom",
            Self::Float => "Float",
        }
    }
}

pub fn drop_target_at(
    x: f64,
    y: f64,
    viewport_width: f64,
    viewport_height: f64,
) -> Option<DropTarget> {
    let vw = valid_viewport(viewport_width, FALLBACK_VIEWPORT_WIDTH);
    let vh = valid_viewport(viewport_height, FALLBACK_VIEWPORT_HEIGHT);
    let float_left = vw / 2.0 - 80.0;
    let float_top = vh * 0.28;
    if x >= float_left && x <= float_left + 160.0 && y >= float_top && y <= float_top + 64.0 {
        return Some(DropTarget::Float);
    }
    if y >= vh - 96.0 {
        return Some(DropTarget::Bottom);
    }
    if x <= 96.0 {
        return Some(DropTarget::Left);
    }
    if x >= vw - 96.0 {
        return Some(DropTarget::Right);
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeEdge {
    North,
    South,
    East,
    West,
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
}

impl ResizeEdge {
    pub fn has_north(self) -> bool {
        matches!(self, Self::North | Self::NorthEast | Self::NorthWest)
    }
    pub fn has_south(self) -> bool {
        matches!(self, Self::South | Self::SouthEast | Self::SouthWest)
    }
    pub fn has_east(self) -> bool {
        matches!(self, Self::East | Self::NorthEast | Self::SouthEast)
    }
    pub fn has_west(self) -> bool {
        matches!(self, Self::West | Self::NorthWest | Self::SouthWest)
    }
    pub fn cursor(self) -> &'static str {
        match self {
            Self::North | Self::South => "ns-resize",
            Self::East | Self::West => "ew-resize",
            Self::NorthEast | Self::SouthWest => "nesw-resize",
            Self::NorthWest | Self::SouthEast => "nwse-resize",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragRegionState {
    pub region: RegionId,
    pub grab_x: f64,
    pub grab_y: f64,
    pub ghost_x: f64,
    pub ghost_y: f64,
    pub ghost_width: f64,
    pub ghost_height: f64,
    pub target: Option<DropTarget>,
    pub source_dock: DockSide,
    pub source_rect: Rect,
}

#[allow(clippy::too_many_arguments)]
pub fn resize_floating_rect(
    start: Rect,
    edge: ResizeEdge,
    dx: f64,
    dy: f64,
    min_size: Size,
    max_size: Option<Size>,
    viewport_width: f64,
    viewport_height: f64,
) -> Rect {
    let vw = valid_viewport(viewport_width, FALLBACK_VIEWPORT_WIDTH);
    let vh = valid_viewport(viewport_height, FALLBACK_VIEWPORT_HEIGHT);
    let min_w = min_size.width.max(1.0);
    let min_h = min_size.height.max(1.0);
    let max_w = max_size
        .map(|size| size.width.max(min_w))
        .unwrap_or(vw)
        .min(vw);
    let max_h = max_size
        .map(|size| size.height.max(min_h))
        .unwrap_or(vh)
        .min(vh);

    let mut left = start.x;
    let mut top = start.y;
    let mut right = start.x + start.width;
    let mut bottom = start.y + start.height;

    if edge.has_west() {
        left = (start.x + dx).clamp(0.0, right - min_w);
    }
    if edge.has_east() {
        right = (start.x + start.width + dx).clamp(left + min_w, vw);
    }
    if edge.has_north() {
        top = (start.y + dy).clamp(0.0, bottom - min_h);
    }
    if edge.has_south() {
        bottom = (start.y + start.height + dy).clamp(top + min_h, vh);
    }

    let width = (right - left).clamp(min_w, max_w);
    let height = (bottom - top).clamp(min_h, max_h);
    let x = left.clamp(0.0, (vw - width).max(0.0));
    let y = top.clamp(0.0, (vh - height).max(0.0));
    Rect::new(x, y, width, height)
}

pub fn snap_rect_to_viewport(
    mut rect: Rect,
    viewport_width: f64,
    viewport_height: f64,
    snap: f64,
) -> Rect {
    let vw = valid_viewport(viewport_width, FALLBACK_VIEWPORT_WIDTH);
    let vh = valid_viewport(viewport_height, FALLBACK_VIEWPORT_HEIGHT);
    rect.x = rect.x.clamp(0.0, (vw - rect.width).max(0.0));
    rect.y = rect.y.clamp(0.0, (vh - rect.height).max(0.0));
    if rect.x <= snap {
        rect.x = 0.0;
    } else if vw - (rect.x + rect.width) <= snap {
        rect.x = (vw - rect.width).max(0.0);
    }
    if rect.y <= snap {
        rect.y = 0.0;
    } else if vh - (rect.y + rect.height) <= snap {
        rect.y = (vh - rect.height).max(0.0);
    }
    rect
}

/// Cap transition durations at 120 ms and disable them when reduced motion is on.
pub fn transition_ms(reduced_motion: bool, preferred_ms: u16) -> u16 {
    if reduced_motion {
        0
    } else {
        preferred_ms.min(120)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsTab {
    Appearance,
    Layout,
    Regions,
    Profiles,
    Shortcuts,
    Advanced,
}

impl SettingsTab {
    pub const ALL: [SettingsTab; 6] = [
        SettingsTab::Appearance,
        SettingsTab::Layout,
        SettingsTab::Regions,
        SettingsTab::Profiles,
        SettingsTab::Shortcuts,
        SettingsTab::Advanced,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Appearance => "Appearance",
            Self::Layout => "Layout",
            Self::Regions => "Regions",
            Self::Profiles => "Profiles",
            Self::Shortcuts => "Shortcuts",
            Self::Advanced => "Advanced",
        }
    }
}

pub fn viewport_size() -> (f64, f64) {
    let window = web_sys::window();
    let width = window
        .as_ref()
        .and_then(|window| window.inner_width().ok())
        .and_then(|value| value.as_f64())
        .filter(|value| value.is_finite() && *value > 0.0)
        .unwrap_or(FALLBACK_VIEWPORT_WIDTH);
    let height = window
        .as_ref()
        .and_then(|window| window.inner_height().ok())
        .and_then(|value| value.as_f64())
        .filter(|value| value.is_finite() && *value > 0.0)
        .unwrap_or(FALLBACK_VIEWPORT_HEIGHT);
    (width, height)
}

pub fn viewport_height() -> f64 {
    viewport_size().1
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window().and_then(|window| window.local_storage().ok().flatten())
}

pub fn save_layout_snapshot(layout: &WorkbenchLayout) {
    let Some(storage) = storage() else {
        return;
    };
    let Ok(json) = serialize_workbench_layout(layout) else {
        return;
    };
    let _ = storage.set_item(LAYOUT_STORAGE_KEY, &json);
}

fn save_profiles_snapshot(profiles: &BTreeMap<String, WorkbenchLayout>) {
    let Some(storage) = storage() else {
        return;
    };
    let Ok(json) = serialize_profiles(profiles) else {
        return;
    };
    let _ = storage.set_item(PROFILES_STORAGE_KEY, &json);
}

fn load_layout_from_storage() -> WorkbenchLayout {
    let (width, height) = viewport_size();
    let store = storage();
    let raw = store
        .as_ref()
        .and_then(|store| store.get_item(LAYOUT_STORAGE_KEY).ok().flatten());
    if let Some(text) = raw {
        if let Ok(layout) = parse_workbench_layout(&text) {
            if let Ok(mut clamped) = layout.clamped(width, height) {
                // One-time nudge for layouts saved while the default was flat.
                if let Some(store) = store.as_ref() {
                    let migration_key = "neema.corner-round.v1";
                    if store.get_item(migration_key).ok().flatten().is_none() {
                        if clamped.global.corner_radius == 0 {
                            clamped.global.corner_radius = DEFAULT_CORNER_RADIUS;
                            clamped.theme.effects.corner_radius = DEFAULT_CORNER_RADIUS;
                        }
                        let _ = store.set_item(migration_key, "1");
                    }
                }
                return clamped;
            }
        }
    }
    // Migrate from the old fixed layout key when no v2 layout exists.
    if let Some(legacy) = store
        .and_then(|store| store.get_item(LEGACY_LAYOUT_STORAGE_KEY).ok().flatten())
        .and_then(|text| serde_json::from_str::<LegacyLayout>(&text).ok())
    {
        if legacy.sidebar_width.is_finite() && legacy.panel_height.is_finite() {
            let mut layout = WorkbenchLayout::default();
            layout.region_mut(RegionId::Explorer).rect.width =
                clamp_sidebar_width(legacy.sidebar_width);
            layout.region_mut(RegionId::BottomPanel).rect.height =
                clamp_panel_height(legacy.panel_height, height);
            if let Ok(clamped) = layout.clamped(width, height) {
                return clamped;
            }
        }
    }
    WorkbenchLayout::default()
        .clamped(width, height)
        .unwrap_or_default()
}

#[derive(Deserialize)]
struct LegacyLayout {
    sidebar_width: f64,
    panel_height: f64,
}

fn load_profiles_from_storage() -> BTreeMap<String, WorkbenchLayout> {
    storage()
        .and_then(|storage| storage.get_item(PROFILES_STORAGE_KEY).ok().flatten())
        .and_then(|text| parse_profiles(&text).ok())
        .unwrap_or_default()
}

fn prefers_reduced_motion() -> bool {
    web_sys::window()
        .and_then(|window| {
            window
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .is_some_and(|query| query.matches())
}

fn hex_rgb(color: &str) -> Option<(u8, u8, u8)> {
    let hex = color.strip_prefix('#')?;
    match hex.len() {
        3 | 4 => Some((
            u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()?,
            u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()?,
            u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()?,
        )),
        6 | 8 => Some((
            u8::from_str_radix(&hex[0..2], 16).ok()?,
            u8::from_str_radix(&hex[2..4], 16).ok()?,
            u8::from_str_radix(&hex[4..6], 16).ok()?,
        )),
        _ => None,
    }
}

fn relative_luminance(color: &str) -> Option<f32> {
    let (r, g, b) = hex_rgb(color)?;
    let channel = |value: u8| {
        let normalized = f32::from(value) / 255.0;
        if normalized <= 0.04045 {
            normalized / 12.92
        } else {
            ((normalized + 0.055) / 1.055).powf(2.4)
        }
    };
    Some(0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b))
}

fn contrast_ratio(a: f32, b: f32) -> f32 {
    let lighter = a.max(b);
    let darker = a.min(b);
    (lighter + 0.05) / (darker + 0.05)
}

pub fn accent_ink(accent: &str, dark: &str, light: &str) -> String {
    let Some(accent_lum) = relative_luminance(accent) else {
        return dark.to_owned();
    };
    let dark_lum = relative_luminance(dark).unwrap_or(0.0);
    let light_lum = relative_luminance(light).unwrap_or(1.0);
    if contrast_ratio(accent_lum, dark_lum) >= contrast_ratio(accent_lum, light_lum) {
        dark.to_owned()
    } else {
        light.to_owned()
    }
}

pub fn hex_to_rgba(color: &str, alpha: f32) -> Option<String> {
    let hex = color.strip_prefix('#')?;
    let (r, g, b) = match hex.len() {
        3 | 4 => {
            let r = u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()?;
            let g = u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()?;
            let b = u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()?;
            (r, g, b)
        }
        6 | 8 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            (r, g, b)
        }
        _ => return None,
    };
    Some(format!("rgba({r}, {g}, {b}, {:.3})", alpha.clamp(0.0, 1.0)))
}

/// CSS custom properties emitted on :root for the active layout and theme.
pub fn theme_css_variables(layout: &WorkbenchLayout) -> Vec<(String, String)> {
    let theme = &layout.theme;
    let global = &layout.global;
    let mut vars: Vec<(String, String)> = Vec::new();
    let mut push = |name: &str, value: String| vars.push((name.to_owned(), value));

    push("--bg", theme.surfaces.bg.clone());
    push("--bg-elevated", theme.surfaces.bg_elevated.clone());
    push("--bg-overlay", theme.surfaces.bg_overlay.clone());
    push("--bg-hover", theme.surfaces.bg_hover.clone());
    push("--bg-active", theme.surfaces.bg_active.clone());
    push("--bg-input", theme.surfaces.bg_input.clone());
    push("--border", theme.borders.border.clone());
    push("--border-strong", theme.borders.border_strong.clone());
    push("--focus-ring", theme.borders.focus_ring.clone());
    push("--text", theme.text.text.clone());
    push("--text-muted", theme.text.text_muted.clone());
    push("--text-disabled", theme.text.text_disabled.clone());
    push("--text-inverse", theme.text.text_inverse.clone());
    push("--accent", theme.accent.accent.clone());
    push("--accent-hover", theme.accent.accent_hover.clone());
    push("--accent-soft", theme.accent.accent_soft.clone());
    push(
        "--accent-ink",
        accent_ink(
            &theme.accent.accent,
            &theme.surfaces.bg,
            &theme.text.text_inverse,
        ),
    );
    push("--success", theme.semantic.success.clone());
    push("--warning", theme.semantic.warning.clone());
    push("--error", theme.semantic.error.clone());
    push("--info", theme.semantic.info.clone());
    push("--dirty", theme.semantic.dirty.clone());
    push("--modified", theme.semantic.modified.clone());
    push("--term-bg", theme.terminal.term_bg.clone());
    push("--term-fg", theme.terminal.term_fg.clone());
    push("--term-cursor", theme.terminal.term_cursor.clone());
    push("--term-selection", theme.terminal.term_selection.clone());
    for (name, color) in theme.terminal.ansi.entries() {
        push(
            &format!("--ansi-{}", name.replace('_', "-")),
            color.to_owned(),
        );
    }
    push("--syn-keyword", theme.syntax.keyword.clone());
    push("--syn-string", theme.syntax.string.clone());
    push("--syn-number", theme.syntax.number.clone());
    push("--syn-comment", theme.syntax.comment.clone());
    push("--syn-function", theme.syntax.function.clone());
    push("--syn-type", theme.syntax.ty.clone());
    push("--syn-operator", theme.syntax.operator.clone());
    push("--syn-punctuation", theme.syntax.punctuation.clone());
    push("--shadow-sm", theme.effects.shadow_sm.clone());
    push("--shadow-md", theme.effects.shadow_md.clone());
    push("--shadow-lg", theme.effects.shadow_lg.clone());
    push(
        "--blur-surface",
        if theme.effects.blur_surface {
            "blur(12px)".into()
        } else {
            "none".into()
        },
    );
    push(
        "--transparency",
        format!("{:.3}", theme.effects.transparency.clamp(0.0, 1.0)),
    );
    push("--corner-radius", format!("{}px", global.corner_radius));
    push(
        "--border-opacity",
        format!("{:.3}", global.border_opacity.clamp(0.0, 1.0)),
    );
    push("--panel-gap", format!("{}px", global.panel_gap));
    push("--ui-scale", format!("{:.3}", global.ui_scale));
    push("--font-ui-size", format!("{}px", global.font_size));
    push(
        "--font-mono-size",
        format!("{}px", theme.typography.mono_size),
    );
    push("--icon-size", format!("{}px", global.icon_size));
    push("--folder-color", global.folder_color.clone());
    push(
        "--line-height",
        format!("{:.2}", theme.typography.line_height),
    );
    let ui_font = if global.font_family.trim().is_empty() {
        theme.typography.ui_font.clone()
    } else {
        global.font_family.clone()
    };
    push("--ui-font", ui_font.clone());
    push("--mono-font", theme.typography.mono_font.clone());
    push("--ui", ui_font);
    push("--mono", theme.typography.mono_font.clone());

    let row = global.density.row_height();
    let status = global.density.status_height();
    let tab = global.density.tab_height();
    let pad = global.density.padding();
    push("--density-row-height", format!("{row}px"));
    push("--density-status-height", format!("{status}px"));
    push("--density-tab-height", format!("{tab}px"));
    push("--density-padding", format!("{pad}px"));

    let alpha = 1.0 - theme.effects.transparency.clamp(0.0, 1.0);
    for (name, color) in [
        ("--bg-translucent", theme.surfaces.bg.as_str()),
        (
            "--bg-elevated-translucent",
            theme.surfaces.bg_elevated.as_str(),
        ),
        (
            "--bg-overlay-translucent",
            theme.surfaces.bg_overlay.as_str(),
        ),
    ] {
        let value = hex_to_rgba(color, alpha).unwrap_or_else(|| color.to_owned());
        push(name, value);
    }

    let wallpaper = layout.wallpaper.clamped().unwrap_or_default();
    let panel_alpha = wallpaper.panel_opacity;
    for (name, color) in [
        ("--wallpaper-panel", theme.surfaces.bg.as_str()),
        ("--wallpaper-panel-alt", theme.surfaces.bg_elevated.as_str()),
        ("--wallpaper-editor", theme.terminal.term_bg.as_str()),
    ] {
        let value = hex_to_rgba(color, panel_alpha).unwrap_or_else(|| color.to_owned());
        push(name, value);
    }
    push(
        "--wallpaper-scrim",
        hex_to_rgba(&theme.surfaces.bg, wallpaper.dim).unwrap_or_else(|| "transparent".to_owned()),
    );
    push("--wallpaper-blur", format!("{:.1}px", wallpaper.blur));

    // Aliases keep existing component rules on the same token pipeline.
    push("--editor-bg", theme.terminal.term_bg.clone());
    push("--surface", theme.surfaces.bg.clone());
    push("--surface-alt", theme.surfaces.bg_elevated.clone());
    push("--surface-raised", theme.surfaces.bg_overlay.clone());
    push("--surface-hover", theme.surfaces.bg_hover.clone());
    push("--list-active", theme.surfaces.bg_active.clone());
    push("--border-light", theme.borders.border_strong.clone());
    push("--text-bright", theme.text.text.clone());
    push("--text-dim", theme.text.text_muted.clone());
    push("--accent-bright", theme.accent.accent_hover.clone());
    push("--accent-warm", theme.semantic.modified.clone());
    push("--selection", theme.terminal.term_selection.clone());
    vars
}

pub fn terminal_theme_json(theme: &ThemeTokens) -> String {
    let ansi = &theme.terminal.ansi;
    serde_json::json!({
        "background": theme.terminal.term_bg,
        "foreground": theme.terminal.term_fg,
        "cursor": theme.terminal.term_cursor,
        "cursorAccent": theme.terminal.term_bg,
        "selectionBackground": theme.terminal.term_selection,
        "black": ansi.black,
        "red": ansi.red,
        "green": ansi.green,
        "yellow": ansi.yellow,
        "blue": ansi.blue,
        "magenta": ansi.magenta,
        "cyan": ansi.cyan,
        "white": ansi.white,
        "brightBlack": ansi.bright_black,
        "brightRed": ansi.bright_red,
        "brightGreen": ansi.bright_green,
        "brightYellow": ansi.bright_yellow,
        "brightBlue": ansi.bright_blue,
        "brightMagenta": ansi.bright_magenta,
        "brightCyan": ansi.bright_cyan,
        "brightWhite": ansi.bright_white,
    })
    .to_string()
}

pub fn apply_workbench_theme(layout: &WorkbenchLayout) {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    if let Some(root) = document
        .document_element()
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let style = root.style();
        for (name, value) in theme_css_variables(layout) {
            let _ = style.set_property(&name, &value);
        }
    }
    if let Some(body) = document.body() {
        let _ = body.set_attribute(
            "data-blur-surface",
            if layout.theme.effects.blur_surface {
                "true"
            } else {
                "false"
            },
        );
        let _ = body.set_attribute(
            "data-density",
            match layout.global.density {
                Density::Compact => "compact",
                Density::Normal => "normal",
                Density::Comfortable => "comfortable",
            },
        );
        let _ = body.set_attribute("data-file-icons", layout.global.file_icon_style.as_str());
    }
    crate::bridge::apply_terminal_theme(
        &terminal_theme_json(&layout.theme),
        &layout.theme.typography.mono_font,
        layout.theme.typography.mono_size,
        layout.theme.typography.line_height,
    );
}

pub fn set_wallpaper_active(active: bool) {
    if let Some(body) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.body())
    {
        let _ = body.set_attribute("data-wallpaper", if active { "true" } else { "false" });
    }
}

fn set_body_drag_class(active: bool) {
    if let Some(body) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.body())
    {
        if active {
            let _ = body.class_list().add_1("region-dragging");
            let style = body.style();
            let _ = style.set_property("user-select", "none");
        } else {
            let _ = body.class_list().remove_1("region-dragging");
            let _ = body.style().remove_property("user-select");
        }
    }
}

#[derive(Clone, Copy)]
pub struct LayoutState {
    pub layout: RwSignal<WorkbenchLayout>,
    pub profiles: RwSignal<BTreeMap<String, WorkbenchLayout>>,
    pub wallpaper_file: RwSignal<Option<WallpaperInfo>>,
    pub settings_open: RwSignal<bool>,
    pub settings_tab: RwSignal<SettingsTab>,
    pub settings_snapshot: RwSignal<Option<WorkbenchLayout>>,
    pub settings_wallpaper_snapshot: RwSignal<Option<Option<WallpaperInfo>>>,
    pub palette_open: RwSignal<bool>,
    pub theme_picker_open: RwSignal<bool>,
    pub theme_picker_snapshot: RwSignal<Option<(String, ThemeTokens)>>,
    pub drag: RwSignal<Option<DragRegionState>>,
    pub maximized_region: RwSignal<Option<RegionId>>,
    pub active_floating: RwSignal<Option<RegionId>>,
    pub last_dock: RwSignal<[DockSide; 6]>,
    pub announcement: RwSignal<String>,
    pub reduced_motion: RwSignal<bool>,
}

impl LayoutState {
    pub fn new() -> Self {
        let stored = load_layout_from_storage();
        apply_workbench_theme(&stored);
        set_wallpaper_active(false);
        let default_docks = [
            DockSide::Bottom,
            DockSide::Left,
            DockSide::Left,
            DockSide::Left,
            DockSide::Bottom,
            DockSide::Bottom,
        ];
        Self {
            layout: RwSignal::new(stored),
            profiles: RwSignal::new(load_profiles_from_storage()),
            wallpaper_file: RwSignal::new(None),
            settings_open: RwSignal::new(false),
            settings_tab: RwSignal::new(SettingsTab::Appearance),
            settings_snapshot: RwSignal::new(None),
            settings_wallpaper_snapshot: RwSignal::new(None),
            palette_open: RwSignal::new(false),
            theme_picker_open: RwSignal::new(false),
            theme_picker_snapshot: RwSignal::new(None),
            drag: RwSignal::new(None),
            maximized_region: RwSignal::new(None),
            active_floating: RwSignal::new(None),
            last_dock: RwSignal::new(default_docks),
            announcement: RwSignal::new(String::new()),
            reduced_motion: RwSignal::new(prefers_reduced_motion()),
        }
    }

    pub fn snapshot(self) -> WorkbenchLayout {
        self.layout.get_untracked()
    }

    pub fn start_wallpaper(self) {
        spawn_local(async move {
            match tauri_api::get_wallpaper().await {
                Ok(info) => self.wallpaper_file.set(info),
                Err(error) => tracing::warn!(%error, "could not load wallpaper"),
            }
        });
    }

    pub fn install_persistence(self) {
        apply_workbench_theme(&self.layout.get_untracked());
        let generation = Rc::new(Cell::new(0_u64));
        Effect::new(move |_| {
            let snapshot = self.layout.get();
            let wallpaper_active =
                snapshot.wallpaper.enabled && self.wallpaper_file.get().is_some();
            apply_workbench_theme(&snapshot);
            set_wallpaper_active(wallpaper_active);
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
        let (width, height) = viewport_size();
        let current = self.layout.get_untracked();
        let clamped = current.clamped(width, height).unwrap_or_default();
        if clamped != current {
            self.layout.set(clamped);
        }
    }

    pub fn sidebar_width(self) -> f64 {
        self.layout.get().sidebar_width()
    }

    pub fn panel_height(self) -> f64 {
        self.layout.get().panel_height()
    }

    pub fn panel_max_height(self) -> f64 {
        panel_max_height(viewport_size().1)
    }

    pub fn set_sidebar_width(self, width: f64) {
        let (viewport_width, viewport_height) = viewport_size();
        self.layout.update(|layout| {
            let config = layout.region_mut(RegionId::Explorer);
            config.rect.width = clamp_sidebar_width(width);
            config.rect = clamp_region_rect(
                RegionId::Explorer,
                config.rect,
                config.min_size,
                config.max_size,
                viewport_width,
                viewport_height,
            );
        });
        crate::bridge::schedule_terminal_fit();
    }

    pub fn set_panel_height(self, height: f64) {
        let (viewport_width, viewport_height) = viewport_size();
        self.layout.update(|layout| {
            let config = layout.region_mut(RegionId::BottomPanel);
            config.rect.height = clamp_panel_height(height, viewport_height);
            config.rect = clamp_region_rect(
                RegionId::BottomPanel,
                config.rect,
                config.min_size,
                config.max_size,
                viewport_width,
                viewport_height,
            );
        });
        crate::bridge::schedule_terminal_fit();
    }

    pub fn reset_sidebar_width(self) {
        self.set_sidebar_width(SIDEBAR_WIDTH_DEFAULT);
    }

    pub fn reset_panel_height(self) {
        self.set_panel_height(PANEL_HEIGHT_DEFAULT);
    }

    pub fn visible(self, region: RegionId) -> bool {
        self.layout.with(|layout| layout.visible(region))
    }

    pub fn floating(self, region: RegionId) -> bool {
        self.layout.with(|layout| layout.floating(region))
    }

    pub fn dock(self, region: RegionId) -> DockSide {
        self.layout.with(|layout| layout.dock(region))
    }

    pub fn announce(self, message: impl Into<String>) {
        self.announcement.set(message.into());
    }

    pub fn set_region_visible(self, region: RegionId, visible: bool) {
        self.layout.update(|layout| {
            layout.region_mut(region).visible = visible;
        });
        if visible {
            self.announce(format!("{} shown", region.label()));
        } else {
            if self.active_floating.get_untracked() == Some(region) {
                self.active_floating.set(None);
            }
            self.announce(format!("{} hidden", region.label()));
        }
    }

    pub fn toggle_region(self, region: RegionId) {
        let current = self.visible(region);
        self.set_region_visible(region, !current);
    }

    pub fn toggle_sidebar(self) {
        self.toggle_region(RegionId::Explorer);
    }

    pub fn set_region_dock(self, region: RegionId, side: DockSide) {
        if side == DockSide::Float {
            self.float_region(region);
            return;
        }
        let (viewport_width, viewport_height) = viewport_size();
        self.layout.update(|layout| {
            let config = layout.region_mut(region);
            config.dock = side;
            config.floating = false;
            config.visible = true;
            config.rect = clamp_region_rect(
                region,
                config.rect,
                config.min_size,
                config.max_size,
                viewport_width,
                viewport_height,
            );
        });
        self.last_dock.update(|docks| docks[region.index()] = side);
        self.active_floating.update(|active| {
            if *active == Some(region) {
                *active = None;
            }
        });
        self.announce(format!("{} docked {}", region.label(), side.label()));
        crate::bridge::schedule_terminal_fit();
    }

    pub fn float_region(self, region: RegionId) {
        let (viewport_width, viewport_height) = viewport_size();
        let previous_dock = self.layout.with_untracked(|layout| layout.dock(region));
        if previous_dock != DockSide::Float {
            self.last_dock
                .update(|docks| docks[region.index()] = previous_dock);
        }
        self.layout.update(|layout| {
            let default_rect = default_region_rect(region);
            let config = layout.region_mut(region);
            let width = config.rect.width.max(default_rect.width.min(360.0));
            let height = config.rect.height.max(default_rect.height.min(260.0));
            let x = ((viewport_width - width) / 2.0).max(0.0);
            let y = ((viewport_height - height) / 2.0).max(0.0);
            config.dock = DockSide::Float;
            config.floating = true;
            config.visible = true;
            config.rect = clamp_region_rect(
                region,
                Rect::new(x, y, width, height),
                config.min_size,
                config.max_size,
                viewport_width,
                viewport_height,
            );
        });
        self.bring_to_front(region);
        self.active_floating.set(Some(region));
        self.announce(format!("{} floated", region.label()));
    }

    pub fn re_dock_region(self, region: RegionId) {
        let last = self.last_dock.with_untracked(|docks| docks[region.index()]);
        let side = if last == DockSide::Float {
            DockSide::Left
        } else {
            last
        };
        self.set_region_dock(region, side);
    }

    pub fn close_floating(self, region: RegionId) {
        self.set_region_visible(region, false);
    }

    pub fn bring_to_front(self, region: RegionId) {
        self.layout.update(|layout| {
            let max_z = layout
                .regions
                .values()
                .map(|config| config.z)
                .max()
                .unwrap_or(0);
            layout.region_mut(region).z = max_z.saturating_add(1);
        });
    }

    pub fn set_region_rect(self, region: RegionId, rect: Rect) {
        let (viewport_width, viewport_height) = viewport_size();
        self.layout.update(|layout| {
            let config = layout.region_mut(region);
            config.rect = clamp_region_rect(
                region,
                rect,
                config.min_size,
                config.max_size,
                viewport_width,
                viewport_height,
            );
        });
        crate::bridge::schedule_terminal_fit();
    }

    pub fn move_floating(self, region: RegionId, x: f64, y: f64) {
        let (viewport_width, viewport_height) = viewport_size();
        self.layout.update(|layout| {
            let config = layout.region_mut(region);
            let mut rect = config.rect;
            rect.x = x;
            rect.y = y;
            rect =
                snap_rect_to_viewport(rect, viewport_width, viewport_height, DEFAULT_SNAP_DISTANCE);
            config.rect = clamp_region_rect(
                region,
                rect,
                config.min_size,
                config.max_size,
                viewport_width,
                viewport_height,
            );
        });
    }

    pub fn resize_region(self, region: RegionId, edge: ResizeEdge, dx: f64, dy: f64, start: Rect) {
        let (viewport_width, viewport_height) = viewport_size();
        self.layout.update(|layout| {
            let config = layout.region_mut(region);
            if config.floating {
                let mut next = resize_floating_rect(
                    start,
                    edge,
                    dx,
                    dy,
                    config.min_size,
                    config.max_size,
                    viewport_width,
                    viewport_height,
                );
                next = snap_rect_to_viewport(
                    next,
                    viewport_width,
                    viewport_height,
                    DEFAULT_SNAP_DISTANCE,
                );
                config.rect = next;
            } else {
                match region {
                    RegionId::Explorer => {
                        let width = if edge.has_west() {
                            start.width - dx
                        } else {
                            start.width + dx
                        };
                        config.rect.width = clamp_sidebar_width(width);
                    }
                    RegionId::BottomPanel => {
                        let height = if edge.has_north() {
                            start.height - dy
                        } else {
                            start.height + dy
                        };
                        config.rect.height = clamp_panel_height(height, viewport_height);
                    }
                    _ => {}
                }
                config.rect = clamp_region_rect(
                    region,
                    config.rect,
                    config.min_size,
                    config.max_size,
                    viewport_width,
                    viewport_height,
                );
            }
        });
        crate::bridge::schedule_terminal_fit();
    }

    pub fn reset_region_size(self, region: RegionId) {
        let default_rect = default_region_rect(region);
        self.layout.update(|layout| {
            let config = layout.region_mut(region);
            config.rect.width = default_rect.width;
            config.rect.height = default_rect.height;
        });
        self.reclamp_for_viewport();
        crate::bridge::schedule_terminal_fit();
    }

    pub fn move_floating_step(self, region: RegionId, dx: f64, dy: f64) {
        let rect = self
            .layout
            .with_untracked(|layout| layout.region(region).rect);
        self.move_floating(region, rect.x + dx, rect.y + dy);
    }

    pub fn resize_floating_step(self, region: RegionId, dx: f64, dy: f64) {
        let (viewport_width, viewport_height) = viewport_size();
        self.layout.update(|layout| {
            let config = layout.region_mut(region);
            if !config.floating {
                return;
            }
            let mut rect = config.rect;
            rect.width = (rect.width + dx).max(config.min_size.width);
            rect.height = (rect.height + dy).max(config.min_size.height);
            config.rect = clamp_region_rect(
                region,
                rect,
                config.min_size,
                config.max_size,
                viewport_width,
                viewport_height,
            );
        });
        crate::bridge::schedule_terminal_fit();
    }

    pub fn toggle_region_maximized(self, region: RegionId) {
        let next = if self.maximized_region.get_untracked() == Some(region) {
            None
        } else {
            Some(region)
        };
        self.maximized_region.set(next);
        if let Some(region) = next {
            self.announce(format!("{} maximized", region.label()));
        } else {
            self.announce(format!("{} restored", region.label()));
        }
    }

    pub fn start_region_drag(self, region: RegionId, client_x: f64, client_y: f64) {
        let snapshot = self.layout.get_untracked();
        let config = snapshot.region(region);
        if let Some(element) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.active_element())
            .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = element.blur();
        }
        crate::bridge::blur_terminal();
        crate::bridge::set_terminal_input_enabled(false);
        self.drag.set(Some(DragRegionState {
            region,
            grab_x: client_x - config.rect.x,
            grab_y: client_y - config.rect.y,
            ghost_x: config.rect.x,
            ghost_y: config.rect.y,
            ghost_width: config.rect.width,
            ghost_height: config.rect.height,
            target: None,
            source_dock: config.dock,
            source_rect: config.rect,
        }));
        set_body_drag_class(true);
    }

    pub fn update_region_drag(self, client_x: f64, client_y: f64) {
        let (viewport_width, viewport_height) = viewport_size();
        if let Some(mut state) = self.drag.get_untracked() {
            state.ghost_x =
                (client_x - state.grab_x).clamp(0.0, (viewport_width - state.ghost_width).max(0.0));
            state.ghost_y = (client_y - state.grab_y)
                .clamp(0.0, (viewport_height - state.ghost_height).max(0.0));
            state.target = drop_target_at(client_x, client_y, viewport_width, viewport_height);
            self.drag.set(Some(state));
        }
    }

    pub fn cancel_region_drag(self) {
        self.drag.set(None);
        set_body_drag_class(false);
        crate::bridge::set_terminal_input_enabled(true);
    }

    pub fn finish_region_drag(self) {
        let Some(state) = self.drag.get_untracked() else {
            set_body_drag_class(false);
            crate::bridge::set_terminal_input_enabled(true);
            return;
        };
        self.drag.set(None);
        set_body_drag_class(false);
        crate::bridge::set_terminal_input_enabled(true);
        match state.target {
            Some(DropTarget::Left) => self.set_region_dock(state.region, DockSide::Left),
            Some(DropTarget::Right) => self.set_region_dock(state.region, DockSide::Right),
            Some(DropTarget::Bottom) => self.set_region_dock(state.region, DockSide::Bottom),
            Some(DropTarget::Float) => self.float_region(state.region),
            None => {
                let config = self.layout.get_untracked().region(state.region);
                if config.floating
                    && (config.rect.x != state.source_rect.x
                        || config.rect.y != state.source_rect.y)
                {
                    self.set_region_rect(state.region, state.source_rect);
                }
            }
        }
    }

    pub fn set_theme_tokens(self, tokens: ThemeTokens, name: &str) {
        self.layout.update(|layout| {
            layout.theme = tokens;
            layout.theme_name = name.to_owned();
        });
    }

    pub fn set_theme_name(self, name: &str) {
        if let Some(tokens) = ThemeTokens::builtin(name) {
            self.set_theme_tokens(tokens, name);
        }
    }

    pub fn import_theme(self, json: &str) -> Result<String, String> {
        let file = parse_theme_file(json)?;
        let name = file.name.clone();
        self.set_theme_tokens(file.tokens, &name);
        Ok(name)
    }

    pub fn export_theme(self) -> Result<String, String> {
        let layout = self.layout.get_untracked();
        export_theme_file(&layout.theme_name, &layout.theme)
    }

    pub fn update_global(self, update: impl FnOnce(&mut LayoutGlobal)) {
        self.layout.update(|layout| {
            update(&mut layout.global);
            if let Ok(clamped) = layout.global.clamped() {
                layout.global = clamped;
            }
        });
    }

    pub fn update_wallpaper(self, update: impl FnOnce(&mut WallpaperSettings)) {
        self.layout.update(|layout| {
            update(&mut layout.wallpaper);
            if let Ok(clamped) = layout.wallpaper.clamped() {
                layout.wallpaper = clamped;
            }
        });
    }

    pub fn update_region_config(self, region: RegionId, update: impl FnOnce(&mut RegionConfig)) {
        let (viewport_width, viewport_height) = viewport_size();
        self.layout.update(|layout| {
            let config = layout.region_mut(region);
            update(config);
            if config.floating || config.dock == DockSide::Float {
                config.floating = true;
                config.dock = DockSide::Float;
            } else if config.dock == DockSide::Float {
                config.dock = DockSide::Left;
            }
            config.rect = clamp_region_rect(
                region,
                config.rect,
                config.min_size,
                config.max_size,
                viewport_width,
                viewport_height,
            );
        });
        crate::bridge::schedule_terminal_fit();
    }

    pub fn list_profiles(self) -> Vec<String> {
        self.profiles.with(list_profiles_with)
    }

    pub fn save_profile(self, name: &str) -> Result<(), String> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err("profile name is required".into());
        }
        let layout = self.layout.get_untracked();
        let mut next_layout = layout.clone();
        next_layout.active_profile = trimmed.to_owned();
        if WorkbenchLayout::builtin_profile(trimmed).is_some() {
            // Saving under a built-in name updates the active layout name only;
            // user edits to built-ins are stored as a custom override map entry.
            let mut profiles = self.profiles.get_untracked();
            profiles.insert(trimmed.to_owned(), next_layout.clone());
            self.profiles.set(profiles.clone());
            save_profiles_snapshot(&profiles);
        } else {
            let mut profiles = self.profiles.get_untracked();
            profile_store_save(&mut profiles, trimmed, &next_layout)?;
            self.profiles.set(profiles.clone());
            save_profiles_snapshot(&profiles);
        }
        self.layout.set(next_layout);
        self.announce(format!("Profile {trimmed} saved"));
        Ok(())
    }

    pub fn load_profile(self, name: &str) -> Result<(), String> {
        let stored = self.profiles.get_untracked();
        let mut layout = stored
            .get(name)
            .cloned()
            .or_else(|| WorkbenchLayout::builtin_profile(name))
            .ok_or_else(|| "profile not found".to_string())?;
        layout.active_profile = name.to_owned();
        let (viewport_width, viewport_height) = viewport_size();
        let clamped = layout.clamped(viewport_width, viewport_height)?;
        self.layout.set(clamped);
        self.announce(format!("Profile {name} loaded"));
        crate::bridge::schedule_terminal_fit();
        Ok(())
    }

    pub fn delete_profile(self, name: &str) -> Result<(), String> {
        let mut profiles = self.profiles.get_untracked();
        profile_store_delete(&mut profiles, name)?;
        self.profiles.set(profiles.clone());
        save_profiles_snapshot(&profiles);
        if self
            .layout
            .with_untracked(|layout| layout.active_profile.clone())
            == name
        {
            let _ = self.load_profile("Default");
        }
        self.announce(format!("Profile {name} deleted"));
        Ok(())
    }

    pub fn export_profile(self, name: &str) -> Result<String, String> {
        let stored = self.profiles.get_untracked();
        let layout =
            profile_store_load(&stored, name).ok_or_else(|| "profile not found".to_string())?;
        export_profile_file(name, &layout)
    }

    pub fn import_profile(self, json: &str) -> Result<String, String> {
        let file = parse_profile_file(json)?;
        let mut profiles = self.profiles.get_untracked();
        profiles.insert(file.name.clone(), file.layout);
        self.profiles.set(profiles.clone());
        save_profiles_snapshot(&profiles);
        self.announce(format!("Profile {} imported", file.name));
        Ok(file.name)
    }

    pub fn export_full_config(self) -> Result<String, String> {
        let layout = self.layout.get_untracked();
        let profiles = self.profiles.get_untracked();
        serde_json::to_string_pretty(&serde_json::json!({
            "version": 1,
            "layout": layout,
            "profiles": profiles,
        }))
        .map_err(|error| error.to_string())
    }

    pub fn reset_layout_only(self) {
        let theme = self.layout.with_untracked(|layout| layout.theme.clone());
        let theme_name = self
            .layout
            .with_untracked(|layout| layout.theme_name.clone());
        let wallpaper = self
            .layout
            .with_untracked(|layout| layout.wallpaper.clone());
        let active = self
            .layout
            .with_untracked(|layout| layout.active_profile.clone());
        let next = WorkbenchLayout {
            theme,
            theme_name,
            wallpaper,
            active_profile: active,
            ..WorkbenchLayout::default()
        };
        self.layout.set(next);
        self.reclamp_for_viewport();
        self.announce("Layout reset");
        crate::bridge::schedule_terminal_fit();
    }

    pub fn reset_theme_only(self) {
        self.layout.update(|layout| {
            layout.theme = ThemeTokens::default();
            layout.theme_name = default_theme_name();
            layout.global = LayoutGlobal::default();
            layout.wallpaper = WallpaperSettings::default();
        });
        self.reclamp_for_viewport();
        self.announce("Theme reset");
    }

    pub fn reset_all(self) {
        let defaults = WorkbenchLayout::default();
        self.layout.set(defaults);
        self.reclamp_for_viewport();
        self.announce("Workbench reset");
        crate::bridge::schedule_terminal_fit();
    }

    pub fn open_settings(self, tab: SettingsTab) {
        self.settings_snapshot
            .set(Some(self.layout.get_untracked()));
        self.settings_wallpaper_snapshot
            .set(Some(self.wallpaper_file.get_untracked()));
        self.settings_tab.set(tab);
        self.settings_open.set(true);
    }

    pub fn cancel_settings(self) {
        if let Some(snapshot) = self.settings_snapshot.get_untracked() {
            self.layout.set(snapshot);
        }
        if let Some(snapshot) = self.settings_wallpaper_snapshot.get_untracked() {
            self.wallpaper_file.set(snapshot);
        }
        self.settings_open.set(false);
        self.settings_snapshot.set(None);
        self.settings_wallpaper_snapshot.set(None);
        spawn_local(async {
            if let Err(error) = tauri_api::discard_wallpaper().await {
                tracing::warn!(%error, "could not discard wallpaper selection");
            }
        });
    }

    pub fn apply_settings(self) {
        let snapshot = self.layout.get_untracked();
        save_layout_snapshot(&snapshot);
        let selected = self.wallpaper_file.get_untracked();
        self.settings_open.set(false);
        self.settings_snapshot.set(None);
        self.settings_wallpaper_snapshot.set(None);
        let path = selected.as_ref().map(|info| info.path.clone());
        let name = selected.as_ref().map(|info| info.name.clone());
        spawn_local(async move {
            if let Err(error) = tauri_api::commit_wallpaper(path, name).await {
                tracing::warn!(%error, "could not save wallpaper");
                self.announce(format!("Could not save wallpaper: {}", error.message));
            }
        });
        self.announce("Settings applied");
    }

    pub fn toggle_palette(self) {
        self.palette_open.update(|open| *open = !*open);
    }

    pub fn close_palette(self) {
        self.palette_open.set(false);
    }

    pub fn open_theme_picker(self) {
        self.palette_open.set(false);
        let current = self.layout.get_untracked();
        self.theme_picker_snapshot
            .set(Some((current.theme_name, current.theme)));
        self.theme_picker_open.set(true);
    }

    pub fn preview_theme(self, name: &str) {
        if let Some(tokens) = ThemeTokens::builtin(name) {
            self.set_theme_tokens(tokens, name);
        }
    }

    pub fn accept_theme_picker(self) {
        let name = self
            .layout
            .with_untracked(|current| current.theme_name.clone());
        self.theme_picker_snapshot.set(None);
        self.theme_picker_open.set(false);
        self.announce(format!("Color theme: {name}"));
    }

    pub fn cancel_theme_picker(self) {
        if let Some((name, theme)) = self.theme_picker_snapshot.get_untracked() {
            self.layout.update(|current| {
                current.theme = theme;
                current.theme_name = name;
            });
        }
        self.theme_picker_open.set(false);
        self.theme_picker_snapshot.set(None);
    }

    pub fn reduced_motion_ms(self, preferred: u16) -> u16 {
        transition_ms(self.reduced_motion.get_untracked(), preferred)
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
    fn default_layout_matches_the_shipped_catppuccin_dotmatrix_config() {
        let layout = WorkbenchLayout::default()
            .clamped(FALLBACK_VIEWPORT_WIDTH, FALLBACK_VIEWPORT_HEIGHT)
            .expect("defaults clamp");

        assert_eq!(layout.active_profile, "Default");
        assert_eq!(layout.theme_name, "Catppuccin");
        assert_eq!(
            layout.theme,
            ThemeTokens::builtin("Catppuccin").expect("Catppuccin theme")
        );
        assert_eq!(layout.global.density, Density::Normal);
        assert_eq!(layout.global.corner_radius, 6);
        assert_eq!(layout.global.panel_gap, 8);
        assert_eq!(layout.global.border_opacity, 1.0);
        assert_eq!(layout.global.font_family, "DotMatrix Mono");
        assert_eq!(layout.global.font_size, 20);
        assert_eq!(layout.global.icon_size, 20);
        assert_eq!(layout.global.ui_scale, 1.0);
        assert_eq!(layout.global.file_icon_style, FileIconStyle::Colored);
        assert_eq!(layout.global.folder_color, "#00fdff");
        assert!(!layout.wallpaper.enabled);
        assert_eq!(layout.wallpaper.fit, WallpaperFit::Cover);
        assert_eq!(layout.wallpaper.dim, DEFAULT_WALLPAPER_DIM);
        assert_eq!(layout.wallpaper.blur, 0.0);
        assert_eq!(
            layout.wallpaper.panel_opacity,
            DEFAULT_WALLPAPER_PANEL_OPACITY
        );

        assert_eq!(layout.sidebar_width(), 238.0);
        assert_eq!(layout.panel_height(), 336.9);
        assert_eq!(
            layout.region(RegionId::TitleBar).rect,
            Rect::new(0.0, 0.0, 1109.0, 38.0)
        );
        assert_eq!(
            layout.region(RegionId::ActivityBar).rect,
            Rect::new(8.0, 25.0, 46.0, 702.0)
        );
        assert_eq!(
            layout.region(RegionId::Explorer).rect,
            Rect::new(56.0, 25.0, 238.0, 702.0)
        );
        assert_eq!(
            layout.region(RegionId::Editor).rect,
            Rect::new(221.0, 46.0, 888.0, 414.0)
        );
        assert_eq!(
            layout.region(RegionId::BottomPanel).rect,
            Rect::new(221.0, 218.1, 888.0, 336.9)
        );
        assert_eq!(
            layout.region(RegionId::StatusBar).rect,
            Rect::new(0.0, 705.0, 1109.0, 22.0)
        );
        for region in RegionId::ALL {
            let config = layout.region(region);
            assert!(config.visible);
            assert!(!config.floating);
        }
    }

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
    fn clamps_regions_and_floating_rects() {
        let layout = WorkbenchLayout::default();
        let clamped = layout.clamped(900.0, 600.0).expect("clamp");
        assert!(clamped.sidebar_width() >= SIDEBAR_WIDTH_MIN);
        assert!(clamped.sidebar_width() <= SIDEBAR_WIDTH_MAX);
        assert!(clamped.panel_height() <= panel_max_height(600.0));

        let start = Rect::new(100.0, 100.0, 300.0, 200.0);
        let resized = resize_floating_rect(
            start,
            ResizeEdge::SouthEast,
            40.0,
            30.0,
            Size::new(120.0, 80.0),
            Some(Size::new(320.0, 260.0)),
            900.0,
            600.0,
        );
        assert_eq!(resized.width, 320.0);
        assert_eq!(resized.height, 230.0);
        let min_resized = resize_floating_rect(
            start,
            ResizeEdge::NorthWest,
            500.0,
            500.0,
            Size::new(120.0, 80.0),
            None,
            900.0,
            600.0,
        );
        assert_eq!(min_resized.width, 120.0);
        assert_eq!(min_resized.height, 80.0);
    }

    #[test]
    fn snaps_floating_rects_to_edges() {
        let rect = Rect::new(5.0, 3.0, 100.0, 100.0);
        let snapped = snap_rect_to_viewport(rect, 500.0, 400.0, 8.0);
        assert_eq!(snapped.x, 0.0);
        assert_eq!(snapped.y, 0.0);
    }

    #[test]
    fn round_trips_layout_json() {
        let mut layout = WorkbenchLayout::default();
        layout.region_mut(RegionId::Explorer).rect.width = 340.0;
        layout.global.density = Density::Compact;
        layout.theme = ThemeTokens::neema_midnight();
        layout.theme_name = "Neema Midnight".into();
        let json = serialize_workbench_layout(&layout).expect("serialize");
        let restored = parse_workbench_layout(&json).expect("parse");
        assert_eq!(restored.sidebar_width(), 340.0);
        assert_eq!(restored.global.density, Density::Compact);
        assert_eq!(restored.theme, layout.theme);
    }

    #[test]
    fn rejects_nan_infinity_and_malformed_layout_json() {
        assert!(parse_workbench_layout("not json").is_err());
        let mut layout = WorkbenchLayout::default();
        layout.region_mut(RegionId::Explorer).rect.width = f64::NAN;
        let json = serialize_workbench_layout(&layout).expect("serialize");
        assert!(parse_workbench_layout(&json).is_err());
        let mut layout = WorkbenchLayout::default();
        layout.global.ui_scale = f64::INFINITY as f32;
        let json = serialize_workbench_layout(&layout).expect("serialize");
        assert!(parse_workbench_layout(&json).is_err());
        assert!(parse_workbench_layout(r#"{"regions":{},"global":{},"theme":{}}"#).is_err());
    }

    #[test]
    fn clamps_out_of_range_values_on_load() {
        let mut layout = WorkbenchLayout::default();
        layout.global.ui_scale = 9.0;
        layout.theme.effects.transparency = 4.0;
        layout.region_mut(RegionId::Explorer).rect.width = 9999.0;
        let json = serialize_workbench_layout(&layout).expect("serialize");
        let restored = parse_workbench_layout(&json).expect("parse");
        assert!(restored.global.ui_scale <= MAX_UI_SCALE);
        assert_eq!(restored.theme.effects.transparency, 1.0);
        assert_eq!(restored.sidebar_width(), SIDEBAR_WIDTH_MAX);
    }

    #[test]
    fn profile_save_load_delete_round_trip() {
        let mut profiles = BTreeMap::new();
        let mut layout = WorkbenchLayout::default();
        layout.region_mut(RegionId::Explorer).rect.width = 320.0;
        profile_store_save(&mut profiles, "Work", &layout).expect("save");
        let loaded = profile_store_load(&profiles, "Work").expect("load");
        assert_eq!(loaded.sidebar_width(), 320.0);
        assert!(profile_store_load(&profiles, "Focus").is_some());
        assert!(profile_store_load(&profiles, "Missing").is_none());
        profile_store_delete(&mut profiles, "Work").expect("delete");
        assert!(!profiles.contains_key("Work"));
        assert!(profile_store_delete(&mut profiles, "Default").is_err());
    }

    #[test]
    fn profile_import_rejects_malformed_json_and_unknown_keys() {
        assert!(parse_profile_file("not json").is_err());
        assert!(parse_profile_file(r#"{"version":1,"name":"X","layout":{}}"#).is_err());
        let layout = WorkbenchLayout {
            active_profile: "X".into(),
            ..WorkbenchLayout::default()
        };
        let exported = export_profile_file("X", &layout).expect("export");
        let imported = parse_profile_file(&exported).expect("import");
        assert_eq!(imported.name, "X");
        let unknown = exported.replacen("\"layout\"", "\"extra\":true,\"layout\"", 1);
        assert!(parse_profile_file(&unknown).is_err());
    }

    #[test]
    fn validates_theme_tokens_and_theme_files() {
        let theme = ThemeTokens::neema_black();
        assert!(theme.validate().is_ok());
        let exported = export_theme_file("Neema Black", &theme).expect("export");
        let parsed = parse_theme_file(&exported).expect("import");
        assert_eq!(parsed.name, "Neema Black");
        let mut bad = theme.clone();
        bad.surfaces.bg = "not-a-color".into();
        assert!(bad.validate().is_err());
        let unknown = exported.replacen("\"version\"", "\"unknown\":1,\"version\"", 1);
        assert!(parse_theme_file(&unknown).is_err());
        let clamped = ThemeTokens {
            effects: EffectTokens {
                transparency: 5.0,
                corner_radius: 200,
                border_opacity: -1.0,
                ..theme.effects.clone()
            },
            ..theme
        }
        .validate()
        .expect("clamped");
        assert_eq!(clamped.effects.transparency, 1.0);
        assert_eq!(clamped.effects.corner_radius, MAX_CORNER_RADIUS);
        assert_eq!(clamped.effects.border_opacity, 0.0);
    }

    #[test]
    fn emits_css_variables_for_theme_tokens() {
        let mut layout = WorkbenchLayout::default();
        layout.theme.effects.transparency = 0.5;
        layout.theme.effects.blur_surface = true;
        let vars = theme_css_variables(&layout);
        let lookup = |name: &str| {
            vars.iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.clone())
        };
        assert_eq!(lookup("--bg").as_deref(), Some("#1E1D2D"));
        assert_eq!(lookup("--term-cursor").as_deref(), Some("#89B4FA"));
        assert_eq!(lookup("--blur-surface").as_deref(), Some("blur(12px)"));
        assert_eq!(
            lookup("--bg-translucent").as_deref(),
            Some("rgba(30, 29, 45, 0.500)")
        );
        assert!(lookup("--ansi-bright-magenta").is_some());
        assert!(lookup("--syn-keyword").is_some());
    }

    #[test]
    fn clamps_wallpaper_settings_and_emits_wallpaper_variables() {
        let mut layout = WorkbenchLayout::default();
        assert_eq!(layout.wallpaper, WallpaperSettings::default());
        layout.wallpaper.dim = 4.0;
        layout.wallpaper.blur = 999.0;
        layout.wallpaper.panel_opacity = 0.0;
        let clamped = layout.clamped(1000.0, 800.0).expect("clamp");
        assert_eq!(clamped.wallpaper.dim, MAX_WALLPAPER_DIM);
        assert_eq!(clamped.wallpaper.blur, MAX_WALLPAPER_BLUR);
        assert_eq!(clamped.wallpaper.panel_opacity, MIN_WALLPAPER_PANEL_OPACITY);

        let vars = theme_css_variables(&clamped);
        let lookup = |name: &str| {
            vars.iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.clone())
        };
        assert_eq!(
            lookup("--wallpaper-panel").as_deref(),
            Some("rgba(30, 29, 45, 0.350)")
        );
        assert_eq!(lookup("--wallpaper-blur").as_deref(), Some("40.0px"));
        assert!(lookup("--wallpaper-scrim").is_some());

        let mut invalid = WorkbenchLayout::default();
        invalid.wallpaper.blur = f32::NAN;
        assert!(invalid.clamped(1000.0, 800.0).is_err());
    }

    #[test]
    fn layouts_without_wallpaper_settings_keep_defaults() {
        let layout = WorkbenchLayout::default();
        let mut value = serde_json::to_value(&layout).expect("serialize");
        value.as_object_mut().expect("object").remove("wallpaper");
        let restored = parse_workbench_layout(&value.to_string()).expect("parse");
        assert_eq!(restored.wallpaper, WallpaperSettings::default());
    }

    #[test]
    fn wallpaper_fit_maps_to_css() {
        assert_eq!(WallpaperFit::Cover.css_size(), "cover");
        assert_eq!(WallpaperFit::Contain.css_size(), "contain");
        assert_eq!(WallpaperFit::Stretch.css_size(), "100% 100%");
        assert_eq!(WallpaperFit::Tile.css_repeat(), "repeat");
        assert_eq!(WallpaperFit::Cover.css_repeat(), "no-repeat");
    }

    #[test]
    fn reduced_motion_caps_transitions_at_120ms() {
        assert_eq!(transition_ms(true, 150), 0);
        assert_eq!(transition_ms(false, 150), 120);
        assert_eq!(transition_ms(false, 80), 80);
    }

    #[test]
    fn detects_drop_targets() {
        assert_eq!(
            drop_target_at(20.0, 300.0, 1000.0, 800.0),
            Some(DropTarget::Left)
        );
        assert_eq!(
            drop_target_at(980.0, 300.0, 1000.0, 800.0),
            Some(DropTarget::Right)
        );
        assert_eq!(
            drop_target_at(500.0, 760.0, 1000.0, 800.0),
            Some(DropTarget::Bottom)
        );
        assert_eq!(
            drop_target_at(500.0, 280.0, 1000.0, 800.0),
            Some(DropTarget::Float)
        );
        assert_eq!(drop_target_at(400.0, 200.0, 1000.0, 800.0), None);
    }
}
