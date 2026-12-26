# layout

neema now uses a plasma-style workbench layout model. the fixed flex shell is still the default, but every region is described by `WorkbenchLayout` in `crates/ui/src/layout.rs` and can be moved, resized, hidden, floated or re-docked.

# regions

`RegionId` = `title_bar | activity_bar | explorer | editor | bottom_panel | status_bar`

`RegionConfig` fields:

| field | type | meaning |
| --- | --- | --- |
| `visible` | bool | hidden regions leave no gap and keep their last size |
| `floating` | bool | rendered in the fixed floating portal layer |
| `dock` | `left \| right \| bottom \| float` | current dock side |
| `rect` | `{ x, y, width, height }` | logical px rect |
| `min_size` | `{ width, height }` | minimum logical size |
| `max_size` | optional `{ width, height }` | optional maximum logical size |
| `z` | i32 | floating window stacking order |

defaults ship the Catppuccin workbench with the DotMatrix Mono interface font at 20px, 20px icons, a `#00fdff` folder tint and wallpaper off. region defaults use a 1109 x 727 logical space: title bar 38px, activity bar 46px, explorer 238px, editor 888 x 414px, bottom panel 336.9px and status bar 22px. sizes are clamped on load, on change and on window resize. explorer width stays in 180..480px and the bottom panel height stays at or below 70% of the viewport height.

# global settings

`LayoutGlobal`: `density` (`compact | normal | comfortable`), `corner_radius` (0..16), `panel_gap` (0..24), `border_opacity` (0..1), `font_family`, `font_size` (9..24), `icon_size` (10..48), `ui_scale` (0.5..2.0).

density sets row height (22 / 24 / 28), tab height, status height and padding. default corner radius is 6px for soft panel corners; 0–16px is configurable in settings.

# persistence and migration

- layout storage key: `neema.workbench.v2`
- profiles storage key: `neema.profiles.v1`
- layout writes are debounced by 150ms.
- startup parses, validates and clamps the stored layout.
- parse/shape errors and non-finite values (`NaN`, `Infinity`) fall back to defaults.
- old `neema.layout.v1` (`{"sidebar_width":260,"panel_height":280}`) is read once when no v2 layout exists and migrated into the v2 region rects.
- `active_profile` and `theme_name` are stored inside the layout object.

# layout profiles

built-ins: `Default`, `Focus`, `Wide`. user profiles are stored in `neema.profiles.v1` as `{ "version": 1, "profiles": { name: WorkbenchLayout } }`.

API on `LayoutState`: `list_profiles()`, `save_profile(name)`, `load_profile(name)`, `delete_profile(name)`, `export_profile(name)`, `import_profile(json)`. profile exports use `{ "version": 1, "name": "...", "layout": WorkbenchLayout }` and reject malformed or unknown-key JSON.

# move, dock, float, hide

- every region header has a 6-dot drag grip (`components/region_header.rs`). dragging shows a translucent ghost and left / right / bottom / float drop zones. dropping re-docks or floats the region; `Esc` cancels.
- double-clicking a region header toggles maximize/restore; the bottom panel header uses the same maximize signal as `⌘J`.
- floating windows (`components/floating_window.rs`) are in-webview portal panels with title bar, grip, close, dock-back button, 8 resize handles, viewport clamping and 8px edge snapping. active floating window shortcuts: `⌘⇧←/→` move by 16px, `⌘⇧↑/↓` resize by 16px, `⌘⇧D` re-docks, `Esc` closes.
- resize handles (`components/resize_handle.rs`) use pointer capture, 8px hit area, 1px center line, 2px focus-ring highlight at 40% opacity, arrow keys (8px), Home/End, `aria-valuenow` and double-click reset. resizing triggers a debounced 100ms terminal fit and updates the pty size.
- drag gestures blur the terminal, disable xterm stdin and lock text selection; `Esc` restores.

# shortcuts

| shortcut | action |
| --- | --- |
| `⌘O` / `⌘⇧O` | open folder / reopen last folder |
| `⌘S` | save active editor tab |
| `⌘B` | toggle explorer |
| `⌘J` | maximize or restore bottom panel (shows it first if hidden) |
| `⌘⇧J` | show or hide terminal panel |
| `⌘K` / `⌘\`` | clear / focus terminal |
| `⌘⇧B` | toggle activity bar |
| `⌘⇧S` | toggle status bar |
| `⌘⇧T` | toggle title bar |
| `⌘=` / `⌘+` / `⌘-` / `⌘0` | zoom in / zoom out / reset zoom |
| `⌘,` | open settings |
| `⌘⇧P` | command palette |
| `⌘⇧D` | dock active floating region back |
| `⌘⇧←/→` | move active floating window 16px |
| `⌘⇧↑/↓` | resize active floating window 16px |
| `Esc` | cancel drag / close palette, settings or floating region |

shortcuts that could conflict with full-screen terminal apps still skip while the alternate screen buffer is active.

# command palette

`⌘⇧P` opens the palette with entries for `Preferences: Color Theme`, opening settings, resetting layout, saving/loading a layout profile, showing/hiding each region and switching any built-in theme.

# settings overlay

`⌘,` opens a focus-trapped settings dialog with Appearance, Layout, Regions, Profiles, Shortcuts and Advanced tabs. changes preview live; Cancel restores the snapshot taken when settings opened; Apply persists.
