<p align="center">
    <img src="icons/app-icon.png" alt="neema app icon" width="120">
</p>

# neema is a minimal rust workbench for files, code and cli agents.

<p align="center">
    <img src="assets/background-wallpaper.png" alt="neema workbench with a background wallpaper, dotted separators and the terminal panel hidden" width="800">
</p>

[![](https://img.shields.io/badge/github-zuck30%2Fneema-58a6ff?style=flat-square&labelColor=0d1117&logo=github&logoColor=58a6ff)](https://github.com/zuck30/neema)
[![](https://img.shields.io/badge/website-zuck30.github.io%2Fneema-58a6ff?style=flat-square&labelColor=0d1117)](https://zuck30.github.io/neema/)
[![](https://img.shields.io/badge/download-latest%20release-58a6ff?style=flat-square&labelColor=0d1117&logo=apple&logoColor=58a6ff)](https://github.com/zuck30/neema/releases/latest)
[![](https://img.shields.io/badge/rust-frontend%20%2B%20backend-58a6ff?style=flat-square&labelColor=0d1117&logo=rust&logoColor=58a6ff)](https://www.rust-lang.org)
[![](https://img.shields.io/badge/tauri-2-58a6ff?style=flat-square&labelColor=0d1117&logo=tauri&logoColor=58a6ff)](https://tauri.app)
[![](https://img.shields.io/badge/leptos-0.8-58a6ff?style=flat-square&labelColor=0d1117)](https://leptos.dev)
[![](https://img.shields.io/badge/platform-macos%20universal-58a6ff?style=flat-square&labelColor=0d1117&logo=apple&logoColor=58a6ff)](https://github.com/zuck30/neema/releases/latest)

# the goal was simple: a minimal workspace to see my file trees, edit code and run my cli agents, with files, editor and terminal as the whole interface.

# what neema does.

<p align="center">
    <img src="assets/what-neema-does.png" alt="what neema does: workbench shell, multi-tab editor, real terminal, lazy explorer, layouts, themes and built-in updates" width="900">
</p>

# themes and customization.

open the command palette with `⌘⇧P` and run `Preferences: Color Theme` to switch themes the same way as VS Code: type to filter, press `↑`/`↓` to preview live, `Enter` or click to apply, and `Esc` to revert. the same full theme list is in settings (`⌘,` → Appearance → Color theme).

customize layout, regions, profiles, shortcuts and advanced reset/export options from settings (`⌘,`). drag region headers to Left, Right, Bottom or Float drop zones; drag or double-click resize handles; `⌘⇧B`, `⌘⇧S` and `⌘⇧T` toggle activity bar, status bar and title bar. layout is stored in `neema.workbench.v2`, profiles in `neema.profiles.v1`. see [LAYOUT.md](LAYOUT.md) and [THEMING.md](THEMING.md) for schemas and migration notes.

# technologies i built neema with.

<p>
<img src="https://skillicons.dev/icons?i=rust,js,html,css,nodejs,npm,git,github,apple,bash,vscode&perline=11"/>
<img src="icons/app-icon.png" alt="neema" width="48" height="48" />
</p>

<p>
<img src="https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Tauri 2" />
<img src="https://img.shields.io/badge/Leptos-0.8-EF3939?style=flat-square" alt="Leptos" />
<img src="https://img.shields.io/badge/Trunk-wasm%20build-58a6ff?style=flat-square" alt="Trunk" />
<img src="https://img.shields.io/badge/xterm.js-terminal-58a6ff?style=flat-square" alt="xterm.js" />
<img src="https://img.shields.io/badge/portable--pty-real%20pty-58a6ff?style=flat-square" alt="portable-pty" />
<img src="https://img.shields.io/badge/notify-file%20watcher-58a6ff?style=flat-square" alt="notify" />
<img src="https://img.shields.io/badge/Oxanium-font-58a6ff?style=flat-square" alt="Oxanium" />
<img src="https://img.shields.io/badge/vscode--icons-file%20icons-58a6ff?style=flat-square" alt="vscode-icons" />
</p>

# architecture map.

<p align="center">
    <img src="assets/architecture-map.png" alt="neema architecture map: leptos wasm ui, typed tauri ipc and the rust backend" width="900">
</p>

# backend commands

the frontend calls only these typed commands:

<p align="center">
    <img src="assets/backend-commands.png" alt="backend commands: folders and app, tree and files, search and finder, terminal and agents, wallpaper, and events" width="900">
</p>

backend events are `pty_output`, `pty_exit` and `fs_changed`. drag and drop uses tauri window events.

# my workflow inside neema.

<p align="center">
    <img src="assets/workflow.png" alt="my workflow inside neema: explorer, editor, terminal and watcher" width="900">
</p>

# shortcuts i use every day.

<p align="center">
    <img src="assets/shortcuts.png" alt="shortcuts: folder and editor, find and replace, terminal, palette and settings, panels and layout, and floating windows" width="900">
</p>

shortcuts that could conflict with a full-screen terminal app are skipped while the alternate screen buffer is active.

# build and run neema.

requirements: macos on apple silicon, rust stable with the `wasm32-unknown-unknown` target, node.js 20 or newer, npm and trunk 0.22 or newer.

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
npm install
```

```bash
npx tauri dev      # run the full desktop app
npm run dev        # run the trunk dev server only
npm run build      # build the xterm bridge and release wasm
npx tauri build    # create a release desktop bundle
bash scripts/smoke.sh
```

`npm run build:bridge` bundles `crates/ui/src/bridge/xterm_bridge.js` and copies the xterm css, app icon and flat icon pngs into `crates/ui/static/`.

`python3 scripts/build-coding-fonts.py` regenerates the bundled coding fonts: it converts one regular face per family to woff2 in `crates/ui/coding-fonts`, writes `crates/ui/coding-fonts/coding-fonts.css` and `crates/ui/src/fonts.rs`. drop new fonts into `crates/ui/fonts/coding-fonts` and rerun it to add them to the settings pickers.

`bash scripts/smoke.sh` is the ci gate. it runs `cargo fmt --all --check`, clippy for the workspace and wasm target, `cargo test --workspace`, the bridge build and `trunk build --release`.

# performance notes.

measured with the release build on apple silicon and trunk 0.22.2:

<p align="center">
    <img src="assets/performance-notes.png" alt="performance notes: bundle sizes and runtime rules" width="900">
</p>

# <img src="assets/icons/emoji/handshake.webp" alt="" width="30" height="30" align="absmiddle"> security and privacy.

- no analytics, telemetry or accounts; the only network request is the update check against GitHub releases, plus the update download when you choose to install it.
- strict content security policy; only local assets are loaded.
- filesystem commands are limited to the canonicalized opened folder, including symlink resolution checks.
- capabilities are limited to event listening and window dragging for the single main window.
- environment variables and secrets are never logged.

# <img src="assets/icons/emoji/duck.webp" alt="" width="30" height="30" align="absmiddle"> tests i run before pushing.

- backend unit tests cover error mapping, path canonicalization, tree sorting and filtering, ignored folders, pagination, utf-8 and size guards, symlink escape rejection, file and folder creation, recent folder persistence and watcher path reduction.
- backend integration test spawns a real pty, runs a command, checks output, resizes, exits and verifies cleanup.
- frontend unit tests cover tree row flattening and placeholders, cursor positions with utf-16 offsets, syntax tokenizers including source preservation and file icon selection.
