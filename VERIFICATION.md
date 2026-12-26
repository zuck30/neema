# verification

# automated checks

run `bash scripts/smoke.sh`.

it runs:

1. `cargo fmt --all --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo clippy -p neema-ui --target wasm32-unknown-unknown -- -D warnings`
4. `cargo test --workspace`
5. `npm run build:bridge`
6. `trunk build --release`

# manual customization checklist

## layout and regions

- drag the explorer handle: width follows pointer, clamps at 180px and 480px, double-click resets to 238px.
- drag the bottom-panel handle: height follows pointer, clamps at 120px and 70% of viewport height, double-click resets to 336.9px.
- focus a handle and use arrows (8px), Home/End and `aria-valuenow`; double-click resets the edge.
- drag every region header to Left, Right, Bottom and Float drop zones; `Esc` cancels and restores the rect.
- re-dock from a floating window using the dock-back button or `⌘⇧D`; close hides it; `Esc` closes it.
- move floating windows by title bar, resize from all 8 edges/corners, snap within 8px of viewport edges, and bring to front by clicking.
- test floating window keyboard: `⌘⇧←/→` moves 16px, `⌘⇧↑/↓` resizes 16px.
- double-click a region header to maximize/restore (bottom panel mirrors `⌘J`).
- toggle `⌘B`, `⌘J`, `⌘⇧B`, `⌘⇧S`, `⌘⇧T`: hidden regions leave no gap and keep previous sizes.
- shrink window to 900×600: rects reclamp; panel ≤ 70% viewport; no overflow.
- resize bottom panel: terminal `fit()` runs debounced 100ms later and pty cols/rows match.

## persistence and profiles

- reload app: layout, active profile and theme restored from `neema.workbench.v2` / `neema.profiles.v1`.
- corrupt localStorage values fall back cleanly to defaults; legacy `neema.layout.v1` migrates.
- switch Default / Focus / Wide profiles; create a custom profile, save, load, delete.
- export a profile JSON, import it back; malformed or unknown-key JSON is rejected with an error.
- export full config from Advanced; reset all / reset layout only / reset theme only each work as labelled.

## theming and settings

- `⌘,` opens settings; tabs Appearance/Layout/Regions/Profiles/Shortcuts/Advanced all render.
- live preview: edit colors, transparency, opacity, radius, density, scale, fonts, sizes and region config; workbench updates immediately.
- Cancel restores the pre-open snapshot; Apply persists; `Esc` closes; Tab focus is trapped.
- switch built-in themes Neema Black/Midnight/Solar/Light; terminal colors follow and alternate-screen handoff still works.
- transparency 0 gives solid surfaces; transparency > 0 shows translucent surfaces; blur_surface toggles backdrop filter where supported.
- check `⌘⇧P` palette: `Preferences: Color Theme` opens the quick pick, filters, previews with arrows, applies with Enter/click and reverts with Esc.
- check all built-in themes including every bundled vscode theme (Dark+, Dark Modern, Light+, Light Modern, Visual Studio dark/light, High Contrast dark/light, Monokai, Monokai Dimmed, Abyss, Kimbie Dark, Quiet Light, Red, Solarized Dark, Solarized Light, Tomorrow Night Blue).
- check palette entries: open settings, reset layout, save/load profile, show/hide regions, switch themes.
- screen reader live region announces docked, floated and hidden regions.

## verification notes

- automated checks cover clamp logic, layout JSON round-trip, profile save/load/delete, theme token validation, malformed profile import rejection and reduced-motion transition guard in `crates/ui/src/layout.rs`.
- run `bash scripts/smoke.sh` on the dev branch before merging.
- embedded frontend assets are rebuilt whenever `crates/ui/dist` changes because `src-tauri/build.rs` emits rerun-if-changed for the dist directory and index.html.
- the tauri `app.security.csp` header is currently omitted because WKWebView on macOS 26 terminates the web content process when it is present; the app still loads only local bundled assets and the scoped `neema-asset` protocol.

# known notes

- embedded frontend assets are rebuilt whenever `crates/ui/dist` changes because `src-tauri/build.rs` emits rerun-if-changed for the dist directory and index.html.

# notes

- the tauri `app.security.csp` header is currently omitted because WKWebView on macOS 26 terminates the web content process when it is present; the app still loads only local bundled assets and the scoped `neema-asset` protocol.
