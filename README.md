<p align="center">
    <img src="icons/app-icon.png" alt="neema app icon" width="120">
</p>

# neema is a minimal rust workbench for files, code and cli agents.

<p align="center">
    <img src="assets/mimo.webp" alt="neema workbench with the file explorer and a cli agent running in the terminal" width="800">
</p>

<p align="center">
    <img src="assets/multiple-terminals.webp" alt="neema terminal panel split into multiple terminals running separate sessions and cli agents side by side" width="800">
</p>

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

<table border="1" cellspacing="1" cellpadding="8" align="center" style="border-collapse: separate; border-spacing: 1px; margin-left: auto; margin-right: auto; font-size: 14px;">
  <tr><th style="border: 1px solid #8b949e; padding: 8px;">what neema does</th></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">vs code-style workbench with a native overlay title bar, activity bar, explorer, editor tabs, breadcrumbs, terminal panel and status bar.</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">multi-tab text editor with dirty state, save with `⌘S`, line numbers, current-line highlight, cursor `Ln / Col`, markdown preview with `⌘⇧V` and syntax coloring for common languages.</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">real integrated terminal that starts your login shell on a pty with `TERM=xterm-256color`, with resize, colors, mouse, bracketed paste and full-screen programs such as `vim`, `htop` or any cli agent. the running cli agent (opencode, mimocode, claude, codex…) is detected from the pty process tree and shown next to `Terminal`.</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">multiple terminals in one panel: `⌘\` splits the terminal side by side so every pane is its own shell session, which keeps the workspace compact and lets you run several terminals, sessions and cli agents at the same time instead of juggling separate windows.</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">full-screen handoff: when a terminal app switches to the alternate screen buffer, the editor hides and all keys go straight to the pty until the app exits.</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">lazy file explorer with macOS-style folder icons, vscode-icons language icons, new file and new folder actions, inline rename with Enter, hidden files toggle and a refresh action.</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">live workspace updates from one recursive watcher that refreshes only affected directories after a 160 ms debounce and reloads open editor tabs when their files change on disk.</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">folder workflows with a native folder picker, drag and drop, a recent folders menu and automatic reopening of the last folder.</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">kde plasma-style customization: move, resize, hide, dock or float every region (title bar, activity bar, explorer, editor, bottom panel, status bar), save/load/export/import named layout profiles, and collapse hidden panels without leaving gaps.</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">theme system with 21 built-in themes: 17 VS Code built-in themes (Dark+, Dark Modern, Light+, Light Modern, Dark/Light Visual Studio, Dark/Light High Contrast, Monokai, Monokai Dimmed, Abyss, Kimbie Dark, Quiet Light, Red, Solarized Dark/Light, Tomorrow Night Blue) plus Neema Black, Neema Midnight, Neema Solar and Neema Light. switch with `⌘⇧P` then `Preferences: Color Theme`, preview with arrows, apply with Enter, revert with Esc.</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">live theme editor (`⌘,`) for colors, fonts, font sizes, icon size, density, corner radius, transparency, blur, border opacity and UI scale, with 60 bundled coding fonts in the UI and mono font pickers; theme JSON import/export and multiple named workbench profiles.</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">oxanium interface font, flat icon buttons and a themeable workbench palette: 21 built-in themes cover dark, light, high contrast and colorful looks, so the workbench is never locked to one background.</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">built-in updates: neema checks GitHub releases on launch and shows a small update card when a newer version is available, then downloads, verifies the signature and installs it on restart without reinstalling manually.</td></tr>
</table>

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

```text
neema/
  Cargo.toml                     workspace and release profiles
  Trunk.toml                     trunk build and dev server config
  package.json                   frontend bridge, xterm and tauri cli deps
  scripts/
    build-bridge.mjs             bundles xterm_bridge.js and copies static assets
    build-coding-fonts.py        converts the coding-fonts collection into woff2 assets, css and the Rust font list
    smoke.sh                     fmt, clippy, tests and wasm build
  crates/ui/                     leptos frontend in rust
    index.html
    styles.css
    fonts/                       oxanium woff2 files, the coding-fonts collection and licenses
    file-icons/                  MIT vscode-icons svg assets
    flaticons/                   flat icon png assets
    src/
      app.rs                     shell layout and global shortcuts
      store.rs                   folder, tabs, shell, terminal, recent state
      tauri_api.rs               typed tauri command and event wrappers
      tree_state.rs              lazy tree state, paging, visible rows
      syntax.rs                  lightweight tokenizer and language labels
      file_icons.rs              file name to vscode-icons svg mapping
      layout.rs                  workbench layout v2, theme tokens, profiles, storage and clamping
      components/                title bar, activity bar, explorer, editor, terminal, status bar, welcome, toast, icons, resize handles, region headers, floating windows, settings panel, command palette, theme picker
      bridge/
        mod.rs                   wasm-bindgen bindings
        xterm_bridge.js          xterm mounting, resize and alternate screen detection
  src-tauri/                     tauri backend in rust
    tauri.conf.json              window, csp, bundle and build config
    capabilities/default.json    minimum webview permissions
    icons/                       generated application icons
    src/
      main.rs                    binary entry
      lib.rs                     tauri setup, cleanup, command registration
      commands.rs                typed commands and event payloads
      assets.rs                  scoped asset preview protocol for images, video and audio
      state.rs                   root, shell session, watcher, recent folders
      pty.rs                     login shell pty, reader, writer, batching, shutdown
      tree.rs                    directory listing, filtering, sorting, paging
      files.rs                   guarded file read, write, create and rename
      paths.rs                   canonical root checks
      watch.rs                   debounced filesystem watcher
      agent.rs                   cli agent detection from the pty process tree
      git.rs                     optional branch and dirty marker
      error.rs                   domain errors mapped to serializable payloads
  icons/                         source app icon and folder drop icon
```

# backend commands

the frontend calls only these typed commands:

| command | purpose |
| --- | --- |
| `pick_folder()` | native folder picker |
| `open_folder(path)` | validate, canonicalize, remember and watch a folder |
| `list_dir(path, show_hidden, offset, limit)` | page one directory lazily |
| `read_file(path)` | read a utf-8 text file inside the opened folder |
| `write_file(path, content)` | save utf-8 text inside the opened folder |
| `create_entry(parent_path, name, is_dir)` | create a file or folder in the opened root |
| `rename_entry(path, new_name)` | rename a file or folder in the opened root |
| `terminal_agent()` | name of the cli agent running under the shell, if any |
| `get_bootstrap()` | last folder, recent folders and shell name |
| `spawn_shell(cwd, cols, rows)` | start the login shell session |
| `write_pty(session_id, data)` | write base64 bytes to the pty |
| `resize_pty(session_id, cols, rows)` | resize the pty window |
| `kill_pty(session_id)` | stop a shell session cleanly |

backend events are `pty_output`, `pty_exit` and `fs_changed`. drag and drop uses tauri window events.

# my workflow inside neema.

<table border="1" cellspacing="1" cellpadding="8" align="center" style="border-collapse: separate; border-spacing: 1px; margin-left: auto; margin-right: auto; font-size: 14px;">
  <tr>
    <th style="border: 1px solid #8b949e; padding: 8px;">part</th>
    <th style="border: 1px solid #8b949e; padding: 8px;">what it does</th>
  </tr>
  <tr>
    <td style="border: 1px solid #8b949e; padding: 8px;"><strong>explorer</strong></td>
    <td style="border: 1px solid #8b949e; padding: 8px;">opens folders lazily, sorts folders first, hides dotfiles by default, skips noisy folders such as `.git`, `node_modules` and `dist`, pages at 500 entries, creates new files and folders, renames a hovered or focused file inline with Enter, and uses macOS-style folder icons with vscode-icons language icons</td>
  </tr>
  <tr>
    <td style="border: 1px solid #8b949e; padding: 8px;"><strong>editor</strong></td>
    <td style="border: 1px solid #8b949e; padding: 8px;">keeps multiple tabs with their own unsaved contents, highlights rust, typescript, javascript, json, css, html, markdown, python, shell and go, previews images, videos and audio in tabs, confirms before closing dirty tabs, finds and replaces with `⌘F` (all matches highlighted, case toggle, replace one or all), and saves with `⌘S`</td>
  </tr>
  <tr>
    <td style="border: 1px solid #8b949e; padding: 8px;"><strong>terminal</strong></td>
    <td style="border: 1px solid #8b949e; padding: 8px;">runs the login shell from `$SHELL` on a real pty, shows the shell name (for example `zsh`) next to the terminal icon in the panel strip, detects the cli agent running under it and shows its name after `Terminal`, forwards binary-safe base64 bytes to xterm.js, coalesces resize events in one animation frame, splits into side-by-side terminals with `⌘\` where each split is its own shell session, clears with `⌘K`, maximizes with `⌘J`, and hands the whole workspace to full-screen apps</td>
  </tr>
  <tr>
    <td style="border: 1px solid #8b949e; padding: 8px;"><strong>watcher</strong></td>
    <td style="border: 1px solid #8b949e; padding: 8px;">uses one recursive notify watcher, ignores access events and noisy folders, and emits affected parent directories plus changed file paths after a 160 ms debounce so the tree and open tabs stay current</td>
  </tr>
</table>

# shortcuts i use every day.

<table border="1" cellspacing="1" cellpadding="8" align="center" style="border-collapse: separate; border-spacing: 1px; margin-left: auto; margin-right: auto; font-size: 14px;">
  <tr>
    <th style="border: 1px solid #8b949e; padding: 8px;">shortcut</th>
    <th style="border: 1px solid #8b949e; padding: 8px;">action</th>
  </tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘O</code></td><td style="border: 1px solid #8b949e; padding: 8px;">open folder</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘⇧O</code></td><td style="border: 1px solid #8b949e; padding: 8px;">reopen last folder</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘S</code></td><td style="border: 1px solid #8b949e; padding: 8px;">save active editor tab</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘⇧V</code></td><td style="border: 1px solid #8b949e; padding: 8px;">toggle markdown preview for the active tab</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘B</code></td><td style="border: 1px solid #8b949e; padding: 8px;">toggle explorer sidebar</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘J</code></td><td style="border: 1px solid #8b949e; padding: 8px;">maximize or restore terminal panel (shows it first if hidden)</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘⇧J</code></td><td style="border: 1px solid #8b949e; padding: 8px;">show or hide terminal panel</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘F</code></td><td style="border: 1px solid #8b949e; padding: 8px;">find in the active editor file (⇧Enter / Enter step matches, Esc closes)</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘⌥F</code></td><td style="border: 1px solid #8b949e; padding: 8px;">find and replace in the active editor file</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘`</code></td><td style="border: 1px solid #8b949e; padding: 8px;">focus terminal</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘\</code></td><td style="border: 1px solid #8b949e; padding: 8px;">split the terminal into another side-by-side pane</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘K</code></td><td style="border: 1px solid #8b949e; padding: 8px;">clear terminal viewport when not in a full-screen app</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘⇧P</code></td><td style="border: 1px solid #8b949e; padding: 8px;">open command palette (run <code>Preferences: Color Theme</code> to switch themes)</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘,</code></td><td style="border: 1px solid #8b949e; padding: 8px;">open workbench settings</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘⇧B</code></td><td style="border: 1px solid #8b949e; padding: 8px;">toggle activity bar</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘⇧S</code></td><td style="border: 1px solid #8b949e; padding: 8px;">toggle status bar</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘⇧T</code></td><td style="border: 1px solid #8b949e; padding: 8px;">toggle title bar</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘⇧D</code></td><td style="border: 1px solid #8b949e; padding: 8px;">dock active floating panel back</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘⇧←/→</code></td><td style="border: 1px solid #8b949e; padding: 8px;">move active floating panel by 16px</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘⇧↑/↓</code></td><td style="border: 1px solid #8b949e; padding: 8px;">resize active floating panel by 16px</td></tr>
</table>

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

<table border="1" cellspacing="1" cellpadding="8" align="center" style="border-collapse: separate; border-spacing: 1px; margin-left: auto; margin-right: auto; font-size: 14px;">
  <tr>
    <th style="border: 1px solid #8b949e; padding: 8px;">asset or rule</th>
    <th style="border: 1px solid #8b949e; padding: 8px;">number</th>
  </tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">optimized wasm</td><td style="border: 1px solid #8b949e; padding: 8px;">about 949 kb</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">wasm-bindgen loader</td><td style="border: 1px solid #8b949e; padding: 8px;">about 48 kb</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">xterm bridge bundle</td><td style="border: 1px solid #8b949e; padding: 8px;">about 353 kb</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">stylesheet</td><td style="border: 1px solid #8b949e; padding: 8px;">about 28 kb</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">tree page size</td><td style="border: 1px solid #8b949e; padding: 8px;">500 entries per lazy page</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">watcher debounce</td><td style="border: 1px solid #8b949e; padding: 8px;">160 ms</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">pty output batching</td><td style="border: 1px solid #8b949e; padding: 8px;">at most once per 8 ms or 256 kb</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">syntax coloring limit</td><td style="border: 1px solid #8b949e; padding: 8px;">160 kb</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;">editable file limit</td><td style="border: 1px solid #8b949e; padding: 8px;">2 MiB</td></tr>
</table>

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
