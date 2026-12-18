# layout

# shell grid

the app shell is a vertical flex column with a fixed title bar, a flexible workbench row, and a fixed status bar.

| region | size | resizable |
| --- | --- | --- |
| title bar | 38px | no |
| activity bar | 48px wide | no |
| explorer sidebar | default 260px, min 180px, max 480px | yes |
| vertical handle | 8px gutter | drag target |
| main column | flex 1 | fills remaining width |
| editor pane | flex 1 | fills remaining height |
| horizontal handle | 8px gutter | drag target |
| bottom panel | default 280px, min 120px, max viewport_height * 0.7 | yes |
| status bar | 22px | no |

the activity bar and status bar stay fixed. explorer width is applied inline on `.sidebar`; panel height is applied inline on `.terminal-pane`. sized regions use `flex: none`; the editor fills the remaining space. hiding the explorer hides the vertical handle; hiding or maximizing the panel hides the horizontal handle.

# resize handles

- `crates/ui/src/components/resize_handle.rs` defines `VerticalHandle` and `HorizontalHandle`.
- both handles are focusable separators with arrow key, home, end, and double click reset support.
- pointer drag uses pointer capture and updates the matching layout signal with clamping.
- hover and drag show a 2px `#facc15` accent at 40% opacity with a 150ms transition.
- body classes `resizing-v` and `resizing-h` lock the cursor and text selection during a drag.

# visual system

- surfaces are pure black with 1px `#ffffff14` region borders.
- the UI font is Oxanium; code and terminal stay monospace.
- the active accent is `#facc15`, used for the activity bar indicator, active tab underline, resize highlight, and terminal cursor.
- transitions are 120ms or shorter and respect `prefers-reduced-motion`.

# layout state and persistence

- `crates/ui/src/layout.rs` owns `LayoutState`.
- storage key: `neema.layout.v1`.
- persisted shape: `{"sidebar_width":260.0,"panel_height":280.0}`.
- values are clamped on load, on change, and on window resize.
- writes are debounced by 150ms.
- invalid JSON, non-finite numbers, and out-of-range values fall back to defaults.

# responsive rules

- below 1100px width optional status bar items are hidden.
- below 820px the command center path is hidden.
- `prefers-reduced-motion` disables animations and transitions.
