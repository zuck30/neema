Other ongoing projects: [Toppai](https://toppai.co.tz), [Mjumbe](https://mjumbe.vercel.app) and [PapoApp](https://papoapp.netlify.app).

## <img src="assets/icons/emoji/planet.webp" alt="" width="30" height="30" align="absmiddle"> neema, a black vs code-style workbench written in rust.

<p align="center">
    <img src="assets/neema.webp" alt="neema workbench" width="800">
</p>

<div align="center">

## <img src="assets/icons/emoji/peace.webp" alt="" width="30" height="30" align="absmiddle"> this is neema, built by shadrackovsky timothy john mwalyanga (sheldon).
</div>

[![](https://img.shields.io/badge/github-zuck30%2Fneema-58a6ff?style=flat-square&labelColor=0d1117&logo=github&logoColor=58a6ff)](https://github.com/zuck30/neema)
[![](https://img.shields.io/badge/rust-frontend%20%2B%20backend-58a6ff?style=flat-square&labelColor=0d1117&logo=rust&logoColor=58a6ff)](https://www.rust-lang.org)
[![](https://img.shields.io/badge/tauri-2-58a6ff?style=flat-square&labelColor=0d1117&logo=tauri&logoColor=58a6ff)](https://tauri.app)
[![](https://img.shields.io/badge/leptos-0.8-58a6ff?style=flat-square&labelColor=0d1117)](https://leptos.dev)
[![](https://img.shields.io/badge/platform-macos%20apple%20silicon-58a6ff?style=flat-square&labelColor=0d1117&logo=apple&logoColor=58a6ff)](https://github.com/zuck30/neema)
[![](https://img.shields.io/badge/blog-antera.co.tz%2Fblog-58a6ff?style=flat-square&labelColor=0d1117)](https://antera.co.tz/blog)
[![](https://img.shields.io/badge/instagram-sheddysilicon-58a6ff?style=flat-square&labelColor=0d1117&logo=instagram&logoColor=58a6ff)](https://instagram.com/sheddysilicon)

## **hello** <img src="assets/icons/emoji/wave.webp" alt="" width="30" height="30" align="absmiddle"> **neema** is a small desktop workbench written in rust. it gives you a black, visual studio code-style workspace with a file explorer, a multi-tab text editor and a real integrated terminal. open any folder, edit text and code, and run shell commands or cli coding agents.

the frontend is compiled from rust to webassembly with leptos. the backend, terminal session, filesystem access and directory watcher are all rust. the only javascript is a tiny bridge that mounts xterm.js and forwards terminal bytes and backend calls. i built it because i spend all day in a terminal and an editor, and i wanted both to feel instant, quiet and mine.

## <img src="assets/icons/emoji/wrench.webp" alt="" width="30" height="30" align="absmiddle"> what neema does.

- black vs code-style workbench with a native overlay title bar, activity bar, explorer, editor tabs, breadcrumbs, terminal panel and status bar.
- multi-tab text editor with dirty state, save with `⌘S`, line numbers, current-line highlight, cursor `Ln / Col` and syntax coloring for common languages.
- real integrated terminal that starts your login shell on a pty with `TERM=xterm-256color`, with resize, colors, mouse, bracketed paste and full-screen programs such as `vim`, `htop` or any cli agent.
- full-screen handoff: when a terminal app switches to the alternate screen buffer, the editor hides and all keys go straight to the pty until the app exits.
- lazy file explorer with macOS-style folder icons, vscode-icons language icons, new file and new folder actions, hidden files toggle and a refresh action.
- live workspace updates from one recursive watcher that refreshes only affected directories after a 160 ms debounce.
- folder workflows with a native folder picker, drag and drop, a recent folders menu and automatic reopening of the last folder.
- oxanium interface font, flat icon buttons and a pure black workbench palette.

## <img src="assets/icons/emoji/laptop.webp" alt="" width="30" height="30" align="absmiddle"> technologies i built neema with.

<p>
<img src="https://skillicons.dev/icons?i=rust,js,html,css,nodejs,npm,git,github,apple,bash,vscode&perline=11"/>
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

## <img src="assets/icons/emoji/planet.webp" alt="" width="30" height="30" align="absmiddle"> architecture map.

```text
neema/
  Cargo.toml                     workspace and release profiles
  Trunk.toml                     trunk build and dev server config
  package.json                   frontend bridge, xterm and tauri cli deps
  scripts/
    build-bridge.mjs             bundles xterm_bridge.js and copies static assets
    smoke.sh                     fmt, clippy, tests and wasm build
  crates/ui/                     leptos frontend in rust
    index.html
    styles.css
    fonts/                       oxanium variable woff2 files and OFL license
    file-icons/                  MIT vscode-icons svg assets
    flaticons/                   flat icon png assets
    src/
      app.rs                     shell layout and global shortcuts
      store.rs                   folder, tabs, shell, terminal, recent state
      tauri_api.rs               typed tauri command and event wrappers
      tree_state.rs              lazy tree state, paging, visible rows
      syntax.rs                  lightweight tokenizer and language labels
      file_icons.rs              file name to vscode-icons svg mapping
      components/                title bar, activity bar, explorer, editor, terminal, status bar, welcome, toast, icons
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
      state.rs                   root, shell session, watcher, recent folders
      pty.rs                     login shell pty, reader, writer, batching, shutdown
      tree.rs                    directory listing, filtering, sorting, paging
      files.rs                   guarded file read, write and create
      paths.rs                   canonical root checks
      watch.rs                   debounced filesystem watcher
      git.rs                     optional branch and dirty marker
      error.rs                   domain errors mapped to serializable payloads
  icons/                         source app icon and logo
```

### backend commands

the frontend calls only these typed commands:

| command | purpose |
| --- | --- |
| `pick_folder()` | native folder picker |
| `open_folder(path)` | validate, canonicalize, remember and watch a folder |
| `list_dir(path, show_hidden, offset, limit)` | page one directory lazily |
| `read_file(path)` | read a utf-8 text file inside the opened folder |
| `write_file(path, content)` | save utf-8 text inside the opened folder |
| `create_entry(parent_path, name, is_dir)` | create a file or folder in the opened root |
| `get_bootstrap()` | last folder, recent folders and shell name |
| `spawn_shell(cwd, cols, rows)` | start the login shell session |
| `write_pty(session_id, data)` | write base64 bytes to the pty |
| `resize_pty(session_id, cols, rows)` | resize the pty window |
| `kill_pty(session_id)` | stop a shell session cleanly |

backend events are `pty_output`, `pty_exit` and `fs_changed`. drag and drop uses tauri window events.

## <img src="assets/icons/emoji/gamepad.webp" alt="" width="30" height="30" align="absmiddle"> my workflow inside neema.

<table border="1" cellspacing="1" cellpadding="8" align="center" style="border-collapse: separate; border-spacing: 1px; margin-left: auto; margin-right: auto; font-size: 14px;">
  <tr>
    <th style="border: 1px solid #8b949e; padding: 8px;">part</th>
    <th style="border: 1px solid #8b949e; padding: 8px;">what it does</th>
  </tr>
  <tr>
    <td style="border: 1px solid #8b949e; padding: 8px;"><strong>explorer</strong></td>
    <td style="border: 1px solid #8b949e; padding: 8px;">opens folders lazily, sorts folders first, hides dotfiles by default, skips noisy folders such as `.git`, `node_modules` and `dist`, pages at 500 entries, creates new files and folders, and uses macOS-style folder icons with vscode-icons language icons</td>
  </tr>
  <tr>
    <td style="border: 1px solid #8b949e; padding: 8px;"><strong>editor</strong></td>
    <td style="border: 1px solid #8b949e; padding: 8px;">keeps multiple tabs with their own unsaved contents, highlights rust, typescript, javascript, json, css, html, markdown, python, shell and go, confirms before closing dirty tabs, and saves with `⌘S`</td>
  </tr>
  <tr>
    <td style="border: 1px solid #8b949e; padding: 8px;"><strong>terminal</strong></td>
    <td style="border: 1px solid #8b949e; padding: 8px;">runs the login shell from `$SHELL` on a real pty, forwards binary-safe base64 bytes to xterm.js, coalesces resize events in one animation frame, clears with `⌘K`, maximizes with `⌘J`, and hands the whole workspace to full-screen apps</td>
  </tr>
  <tr>
    <td style="border: 1px solid #8b949e; padding: 8px;"><strong>watcher</strong></td>
    <td style="border: 1px solid #8b949e; padding: 8px;">uses one recursive notify watcher, ignores access events, skips ignored folders and emits affected parent directories after a 160 ms debounce</td>
  </tr>
</table>

## <img src="assets/icons/emoji/keyboard.webp" alt="" width="30" height="30" align="absmiddle"> shortcuts i use every day.

<table border="1" cellspacing="1" cellpadding="8" align="center" style="border-collapse: separate; border-spacing: 1px; margin-left: auto; margin-right: auto; font-size: 14px;">
  <tr>
    <th style="border: 1px solid #8b949e; padding: 8px;">shortcut</th>
    <th style="border: 1px solid #8b949e; padding: 8px;">action</th>
  </tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘O</code></td><td style="border: 1px solid #8b949e; padding: 8px;">open folder</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘⇧O</code></td><td style="border: 1px solid #8b949e; padding: 8px;">reopen last folder</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘S</code></td><td style="border: 1px solid #8b949e; padding: 8px;">save active editor tab</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘B</code></td><td style="border: 1px solid #8b949e; padding: 8px;">toggle explorer sidebar</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘J</code></td><td style="border: 1px solid #8b949e; padding: 8px;">maximize or restore terminal panel</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘`</code></td><td style="border: 1px solid #8b949e; padding: 8px;">focus terminal</td></tr>
  <tr><td style="border: 1px solid #8b949e; padding: 8px;"><code>⌘K</code></td><td style="border: 1px solid #8b949e; padding: 8px;">clear terminal viewport when not in a full-screen app</td></tr>
</table>

shortcuts that could conflict with a full-screen terminal app are skipped while the alternate screen buffer is active.

## <img src="assets/icons/emoji/wrench.webp" alt="" width="30" height="30" align="absmiddle"> build and run neema.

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

`bash scripts/smoke.sh` is the ci gate. it runs `cargo fmt --all --check`, clippy for the workspace and wasm target, `cargo test --workspace`, the bridge build and `trunk build --release`.

## <img src="assets/icons/emoji/bulb.webp" alt="" width="30" height="30" align="absmiddle"> performance notes.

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

## <img src="assets/icons/emoji/handshake.webp" alt="" width="30" height="30" align="absmiddle"> security and privacy.

- no analytics, telemetry, accounts or network calls in the app.
- strict content security policy; only local assets are loaded.
- filesystem commands are limited to the canonicalized opened folder, including symlink resolution checks.
- capabilities are limited to event listening and window dragging for the single main window.
- environment variables and secrets are never logged.

## <img src="assets/icons/emoji/duck.webp" alt="" width="30" height="30" align="absmiddle"> tests i run before pushing.

- backend unit tests cover error mapping, path canonicalization, tree sorting and filtering, ignored folders, pagination, utf-8 and size guards, symlink escape rejection, file and folder creation, recent folder persistence and watcher path reduction.
- backend integration test spawns a real pty, runs a command, checks output, resizes, exits and verifies cleanup.
- frontend unit tests cover tree row flattening and placeholders, cursor positions with utf-16 offsets, syntax tokenizers including source preservation and file icon selection.

## <img src="assets/icons/emoji/mail.webp" alt="" width="30" height="30" align="absmiddle"> built by [shadrackovsky](https://github.com/zuck30). mwalyangashadrack@gmail.com or sheldoncodesdaily@gmail.com.
