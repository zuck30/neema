# neema

neema is a small, fast desktop workbench written in rust. it gives you a black, visual studio code-style workspace with a file explorer, a multi-tab text editor, and a real integrated terminal. open any folder, edit text and code, and run shell commands or cli coding agents without extra chrome.

the frontend is compiled from rust to webassembly with leptos. the backend, terminal session, filesystem access, and directory watcher are all rust. the only javascript is a small bridge that mounts xterm.js and forwards terminal bytes and backend calls.

## features

- **black vs code-style workbench** — native overlay title bar, activity bar, explorer, editor tabs, breadcrumbs, terminal panel, and status bar.
- **multi-tab text editor** — editable tabs with dirty state, save with `⌘S`, line numbers, current-line highlight, cursor `Ln / Col`, and lightweight syntax coloring for common languages.
- **real integrated terminal** — starts your login shell on a real pty with `TERM=xterm-256color`; supports resize, colors, mouse, bracketed paste, and full-screen programs such as `vim`, `htop`, or any cli agent.
- **warp-style command composer** — type a command at the bottom of the terminal panel, submit with enter, browse history with up and down arrows, and see the current folder and shell.
- **full-screen handoff** — when a terminal app switches to the alternate screen buffer, the editor and composer hide automatically and all keys go straight to the pty until the app exits.
- **lazy file explorer** — loads directories only when expanded, sorts folders before files, hides dotfiles by default, skips noisy folders, caps pages at 500 entries, and shows a load-more row.
- **live workspace updates** — one recursive watcher watches the opened folder and refreshes only affected directories after a 160 ms debounce.
- **folder workflows** — native folder picker, drag and drop, recent folders menu, and automatic reopening of the last folder.
- **keyboard first** — shortcuts for opening folders, saving, focusing terminal and composer, toggling explorer, and resizing the terminal panel.

## stack

| layer | technology |
| --- | --- |
| desktop shell | tauri 2 |
| frontend ui | rust + leptos 0.8 compiled to wasm |
| frontend build | trunk |
| terminal renderer | xterm.js with `@xterm/addon-fit` and `@xterm/addon-web-links` |
| js bridge | esbuild bundled `xterm_bridge.js` |
| pty | `portable-pty` |
| file watching | `notify` |
| folder picker | `tauri-plugin-dialog` |
| errors and logs | `thiserror`, `tracing`, `tracing-subscriber` |

## requirements

- macos on apple silicon is the primary target.
- rust stable with the `wasm32-unknown-unknown` target.
- node.js 20 or newer and npm.
- trunk 0.22 or newer.
- a desktop webview runtime provided by macos.

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
npm install
```

## development

```bash
npx tauri dev      # run the full desktop app
npm run dev        # run the trunk dev server only
npm run build      # build the xterm bridge and release wasm
npx tauri build    # create a release desktop bundle
bash scripts/smoke.sh
```

`npm run build:bridge` bundles `crates/ui/src/bridge/xterm_bridge.js` and copies the xterm css and app logo into `crates/ui/static/`.

`bash scripts/smoke.sh` is the ci gate. it runs:

1. `cargo fmt --all --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo clippy -p neema-ui --target wasm32-unknown-unknown -- -D warnings`
4. `cargo test --workspace`
5. `npm run build:bridge`
6. `trunk build --release`

## architecture

```text
neema/
  Cargo.toml                     workspace and release profiles
  Trunk.toml                     trunk build and dev server config
  package.json                   frontend bridge, xterm, and tauri cli deps
  scripts/
    build-bridge.mjs             bundles xterm_bridge.js with esbuild
    smoke.sh                     fmt, clippy, tests, and wasm build
  crates/ui/                     leptos frontend in rust
    index.html
    styles.css
    src/
      app.rs                     shell layout and global shortcuts
      store.rs                   folder, tabs, shell, terminal, history, recent state
      tauri_api.rs               typed tauri command and event wrappers
      tree_state.rs              lazy tree state, paging, visible rows
      syntax.rs                  lightweight tokenizer and language labels
      history.rs                 composer history behavior
      components/                title bar, activity bar, explorer, editor, terminal, composer, status bar, welcome, toast
      bridge/
        mod.rs                   wasm-bindgen bindings
        xterm_bridge.js          xterm mounting, IPC forwarding, resize and alternate screen detection
  src-tauri/                     tauri backend in rust
    tauri.conf.json              window, csp, bundle, and build config
    capabilities/default.json    minimum webview permissions
    icons/                       generated application icons
    src/
      main.rs                    binary entry
      lib.rs                     tauri setup, cleanup, command registration
      commands.rs                typed commands and event payloads
      state.rs                   root, shell session, watcher, recent folders
      pty.rs                     login shell pty, reader, writer, batching, shutdown
      tree.rs                    directory listing, filtering, sorting, paging
      files.rs                   guarded utf-8 text read and write
      paths.rs                   canonical root checks
      watch.rs                   debounced filesystem watcher
      git.rs                     optional branch and dirty marker
      error.rs                   domain errors mapped to serializable payloads
  icons/                         source app icon and logo
```

### backend commands

the frontend calls only these small typed commands:

| command | purpose |
| --- | --- |
| `pick_folder()` | native folder picker |
| `open_folder(path)` | validate, canonicalize, remember, and watch a folder |
| `list_dir(path, show_hidden, offset, limit)` | page one directory lazily |
| `read_file(path)` | read a utf-8 text file inside the opened folder |
| `write_file(path, content)` | save utf-8 text inside the opened folder |
| `get_bootstrap()` | last folder, recent folders, and shell name |
| `spawn_shell(cwd, cols, rows)` | start the login shell session |
| `write_pty(session_id, data)` | write base64 bytes to the pty |
| `resize_pty(session_id, cols, rows)` | resize the pty window |
| `kill_pty(session_id)` | stop a shell session cleanly |

backend events are `pty_output`, `pty_exit`, and `fs_changed`. drag and drop uses tauri window events.

### data flow

- the opened root is canonicalized once and stored in backend state. every tree and file command re-checks that the resolved path stays inside the root.
- the pty reader and waiter run on dedicated threads. output is batched for at most 8 ms or 256 kb before one base64 `pty_output` event.
- xterm.js stays outside leptos rendering. it is mounted once and updated through the wasm-bindgen bridge.
- the watcher ignores access events, skips ignored folders such as `.git` and `node_modules`, and emits affected parent directories after debouncing.
- switching folders stops the old watcher, kills the previous shell session, resets editor tabs, and starts a new shell in the new folder.

## editor behavior

- files are edited as utf-8 text. binary files and files larger than 2 MiB are rejected with a plain-language message.
- tabs keep their own unsaved contents. closing a dirty tab asks for confirmation, and switching folders confirms before discarding unsaved edits.
- syntax highlighting covers rust, typescript, javascript, json, css, html, markdown, python, shell, and go. files above 160 kb fall back to plain text to keep typing responsive.
- saving uses the canonical path from the backend and updates the dirty state after the write completes.

## terminal behavior

- the login shell comes from `$SHELL`, falling back to `/bin/zsh`.
- the pty starts with `TERM=xterm-256color` and `COLORTERM=truecolor`.
- terminal input is sent as base64 encoded bytes so control keys, escape sequences, and unicode stay binary safe.
- xterm resize events are coalesced in one animation frame before calling `resize_pty`.
- full-screen applications switch xterm to the alternate buffer. the editor and composer hide until the app exits.
- if the shell exits, the window stays open with an exit message and a restart button.
- closing the window kills the child process and joins its reader and waiter threads.

## shortcuts

| shortcut | action |
| --- | --- |
| `⌘O` | open folder |
| `⌘⇧O` | reopen last folder |
| `⌘S` | save active editor tab |
| `⌘B` | toggle explorer sidebar |
| `⌘J` | maximize or restore terminal panel |
| `` ⌘` `` | focus terminal |
| `⌘⇧P` | focus command composer |
| `⌘K` | clear terminal viewport when not in a full-screen app |
| `enter` | run command from composer |
| `↑` / `↓` | navigate composer history when composer is focused |

shortcuts that could conflict with a full-screen terminal app are skipped while the alternate screen buffer is active.

## performance notes

measured with the release build on apple silicon and trunk 0.22.2:

- optimized wasm: about 949 kb
- wasm-bindgen loader: about 48 kb
- xterm bridge bundle: about 353 kb
- stylesheet: about 28 kb

design limits:

- tree directory pages cap at 500 entries, with lazy expansion only.
- filesystem watcher debounce is 160 ms; access events are ignored.
- pty output batches at most once per 8 ms or 256 kb; keystrokes flush immediately.
- syntax coloring disables above 160 kb; the editor refuses files above 2 MiB.
- blocking filesystem and pty work runs on blocking workers, never on the webview ui thread.

## security and privacy

- no analytics, telemetry, accounts, or network calls in the app.
- strict content security policy; only local assets are loaded.
- filesystem commands are limited to the canonicalized opened folder, including symlink resolution checks.
- capabilities are limited to event listening and window dragging for the single main window.
- environment variables and secrets are never logged.

## testing

- backend unit tests cover error mapping, path canonicalization, tree sorting and filtering, ignored folders, pagination, utf-8 and size guards, symlink escape rejection, recent folder persistence, and watcher path reduction.
- backend integration test spawns a real pty, runs a command, checks output, resizes, exits, and verifies cleanup.
- frontend unit tests cover history navigation, tree row flattening and placeholders, cursor positions with utf-16 offsets, and syntax tokenizers including source preservation.
