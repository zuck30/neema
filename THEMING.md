# theming

`ThemeTokens` in `crates/ui/src/layout.rs` defines every color, effect and typography token. all workbench CSS consumes CSS custom properties emitted on `:root`; `crates/ui/styles.css` contains no hardcoded colors.

# token groups

- surfaces: `bg`, `bg_elevated`, `bg_overlay`, `bg_hover`, `bg_active`, `bg_input`
- borders: `border`, `border_strong`, `focus_ring`
- text: `text`, `text_muted`, `text_disabled`, `text_inverse`
- accent: `accent`, `accent_hover`, `accent_soft`
- semantic: `success`, `warning`, `error`, `info`, `dirty`, `modified`
- terminal: `term_bg`, `term_fg`, `term_cursor`, `term_selection`, `ansi` (16 entries: `black`..`white`, `bright_black`..`bright_white`)
- syntax: `keyword`, `string`, `number`, `comment`, `function`, `type`, `operator`, `punctuation`
- effects: `shadow_sm`, `shadow_md`, `shadow_lg`, `blur_surface`, `transparency` (0..1), `corner_radius` (0..16), `border_opacity` (0..1)
- typography: `ui_font`, `mono_font`, `ui_size`, `mono_size`, `line_height`

# css variables

emitted variables include `--bg`, `--bg-elevated`, `--bg-overlay`, `--bg-hover`, `--bg-active`, `--bg-input`, `--border`, `--border-strong`, `--focus-ring`, `--text`, `--text-muted`, `--text-disabled`, `--text-inverse`, `--accent`, `--accent-hover`, `--accent-soft`, `--accent-ink`, semantic colors, terminal colors and `--ansi-*`, syntax colors `--syn-*`, shadows `--shadow-sm/md/lg`, `--blur-surface`, `--transparency`, `--corner-radius`, `--border-opacity`, `--panel-gap`, `--ui-scale`, `--font-ui-size`, `--font-mono-size`, `--icon-size`, `--line-height`, `--ui-font`, `--mono-font`, and density variables `--density-row-height`, `--density-status-height`, `--density-tab-height`, `--density-padding`.

surface transparency computes `--bg-translucent`, `--bg-elevated-translucent` and `--bg-overlay-translucent`; transparency 0 falls back to solid colors. `blur_surface` toggles `backdrop-filter: blur(12px)` on explorer, terminal, title bar and status bar with a no-op fallback when unsupported.

terminal colors are also pushed into xterm.js through `applyTerminalTheme` (theme colors, mono font, mono size, line height) and survive mounting order.

# built-in themes

nvchad/base46 themes: `OneDark`, `Catppuccin`, `Everforest`, `GruvChad`, `Kanagawa`, `Tokyo Night`, `Night Owl`, `Rosé Pine`, `Oxocarbon`, `Nord`, `Poimandres`, `Everblush`, `DoomChad`, `Gatekeeper`, `Yoru`, `Decay`, `Melange` and `Ayu Dark`. `Catppuccin` is the default theme. syntax and terminal ansi colors use the corresponding base46 palettes.

neema themes: `Neema Black`, `Neema Midnight`, `Neema Solar`, `Neema Light`.

vscode built-in themes: `Dark+ (default dark)`, `Dark Modern`, `Light+ (default light)`, `Light Modern`, `Dark (Visual Studio)`, `Light (Visual Studio)`, `Dark High Contrast`, `Light High Contrast`, `Monokai`, `Monokai Dimmed`, `Abyss`, `Kimbie Dark`, `Quiet Light`, `Red`, `Solarized Dark`, `Solarized Light`, `Tomorrow Night Blue`.

plus `Import…` for a versioned theme JSON in Appearance settings.

## changing themes like vscode

open the command palette with `⌘⇧P` and run `Preferences: Color Theme`. the quick-pick list supports type-to-filter, `↑`/`↓` to preview instantly, `Enter` or click to apply, and `Esc` to revert to the previous theme. the same full list is available under Settings → Appearance → Color theme (and Settings → Profiles / Advanced export flows keep the selected theme).

# theme JSON schema

```json
{
  "version": 1,
  "name": "My Theme",
  "tokens": {
    "surfaces": { "bg": "#000000", "bg_elevated": "#0a0a0a", "bg_overlay": "#111111", "bg_hover": "#1a1a1a", "bg_active": "#1f1f1f", "bg_input": "#0b0b0b" },
    "borders": { "border": "#1f1f1f", "border_strong": "#333333", "focus_ring": "#facc15" },
    "text": { "text": "#d4d4d4", "text_muted": "#9d9d9d", "text_disabled": "#6a6a6a", "text_inverse": "#ffffff" },
    "accent": { "accent": "#3fae8a", "accent_hover": "#6fe0b0", "accent_soft": "#08110d" },
    "semantic": { "success": "#89d185", "warning": "#cca700", "error": "#f14c4c", "info": "#3794ff", "dirty": "#f14c4c", "modified": "#e7b96a" },
    "terminal": { "term_bg": "#000000", "term_fg": "#d4d4d4", "term_cursor": "#facc15", "term_selection": "#264f78", "ansi": { "black": "#000000", "red": "#cd3131", "green": "#0dbc79", "yellow": "#e5e510", "blue": "#2472c8", "magenta": "#bc3fbc", "cyan": "#11a8cd", "white": "#e5e5e5", "bright_black": "#666666", "bright_red": "#f14c4c", "bright_green": "#23d18b", "bright_yellow": "#f5f543", "bright_blue": "#3b8eea", "bright_magenta": "#d670d6", "bright_cyan": "#29b8db", "bright_white": "#e5e5e5" } },
    "syntax": { "keyword": "#569cd6", "string": "#ce9178", "number": "#b5cea8", "comment": "#6a9955", "function": "#dcdcaa", "type": "#4ec9b0", "operator": "#c586c0", "punctuation": "#d4d4d4" },
    "effects": { "shadow_sm": "0 1px 2px rgba(0, 0, 0, 0.35)", "shadow_md": "0 4px 12px rgba(0, 0, 0, 0.35)", "shadow_lg": "0 8px 32px rgba(0, 0, 0, 0.45)", "blur_surface": false, "transparency": 0.0, "corner_radius": 6, "border_opacity": 1.0 },
    "typography": { "ui_font": "Oxanium", "mono_font": "monospace", "ui_size": 13, "mono_size": 13, "line_height": 1.5 }
  }
}
```

`version` must be `1`. unknown keys are rejected by serde; colors must be `#rgb`, `#rrggbb` or `#rrggbbaa` hex strings; numeric fields clamp to their ranges (transparency 0..1, corner radius 0..16, border opacity 0..1, line height 1..2.5, font sizes 9..24).

# theme editor panel

`⌘,` opens settings. Appearance has built-in theme selection, theme JSON import/export, color swatches with native pickers for all tokens, transparency/border opacity/radius/UI scale sliders, density select, UI and mono font pickers, and UI/mono/icon size steppers. changes preview immediately; Cancel restores the snapshot; Apply persists.

# file tree icons

appearance settings include three tree-only icon modes: `Colored` keeps language-specific svg colors, `Monochrome` uses theme text and `Accent` uses the theme accent. `Folder tint` customizes folder gradients in colored mode. the choice and tint persist in the workbench layout and profiles.

# visual rules

- focus ring: 2px `focus_ring` with 2px offset.
- hover/focus/active states derive from tokens.
- transitions are 120ms or shorter and are disabled under `prefers-reduced-motion`.
- terminal alternate-screen handoff and shortcut skipping are preserved.
