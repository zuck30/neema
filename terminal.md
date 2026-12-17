# neema

## goal

neema is a tiny desktop app that wraps a real terminal and a file tree. open it, pick a folder or repo, see the files on the left, run commands on the right, and launch `opencode` inside the terminal like normal. no editor panels, no settings maze, no extra chrome.

## reference

a minimal mix of vscode and warp terminal.

- from vscode: the left file explorer, open folder flow, top bar with folder name and git branch, quiet chrome, keyboard first navigation. no activity bar, no extension mess.
- from warp: a modern terminal surface with a clean command composer at the bottom, clear focus states, command history, and output that feels calm to read.
- keep only what helps you open a folder and run `opencode`. no editor tabs, no git panel, no plugin system, no settings pages.

## brand colors

neema means grace or blessing. the palette should feel calm, warm, intelligent, and slightly playful, not like loud hacker neon.

| role | name | hex | use |
| --- | --- | --- | --- |
| primary | neema green | `#3FAE8A` | prompt, active file, focus, logo mark |
| bright accent | mint light | `#6FE0B0` | cursor, active glow, dark ui highlights |
| secondary | blessing gold | `#E7B96A` | small highlights, badges, warnings |
| ink | deep ink | `#11161B` | dark canvas, text on light |
| panel | slate night | `#182027` | sidebar and panels |
| raised | slate soft | `#232D36` | buttons and hover surfaces |
| light | warm ivory | `#F7F4EC` | text on dark, light canvas |
| muted | mist grey | `#9BA8B2` | secondary text, file tree labels |

dark theme tokens:

```css
:root {
  --bg: #11161B;
  --surface: #182027;
  --surface-raised: #232D36;
  --border: #2D3943;
  --text: #F7F4EC;
  --text-muted: #9BA8B2;
  --accent: #6FE0B0;
  --accent-strong: #3FAE8A;
  --accent-warm: #E7B96A;
}
```

light theme tokens:

```css
:root {
  --bg: #FAF8F2;
  --surface: #F2EEE5;
  --surface-raised: #FFFFFF;
  --border: #D9D2C5;
  --text: #11161B;
  --text-muted: #66727C;
  --accent: #2C8A6C;
  --accent-warm: #B8782A;
}
```

semantic colors:

- success: `#5FD39B`
- warning: `#E7B96A`
- error: `#E06C75`
- info: `#7AA2F7`

usage balance: 60 percent deep ink and slate night, 30 percent warm ivory and mist grey, 10 percent neema green with tiny touches of blessing gold. for the app icon, use a deep ink rounded square, a soft neema green opening or window shape, and one small blessing gold dot.

## layout

```text
+--------------------------------------------------------------+
|  [open folder]  ~/Desktop/GITHUBS/zuck30          [opencode] |
+----------------------+---------------------------------------+
| files                | terminal                              |
| v src                |                                       |
|   main.ts            |  $ opencode                           |
|   styles.css         |  (full opencode tui runs here)        |
| v profile            |                                       |
|   shadrack.pdf       |                                       |
|   README.md          |                                       |
|   package.json       |                                       |
+----------------------+---------------------------------------+
| > type a command...                                  [run]   |
+--------------------------------------------------------------+
```

## important detail

this app is only a shell wrapper around the real `opencode` cli. it does not reimplement opencode or use an sdk. the main surface is a real terminal emulator connected to a shell, and the bottom command input writes to that same pty. when you type `opencode` or press the opencode button, it runs the actual `opencode` cli in the opened folder. opencode's tui needs a real pty so arrows, escape, ctrl keys, mouse events, and pasted text all work. once `opencode` is running, keyboard focus stays in the terminal.

## mvp features

- open folder with a native picker, drag and drop, or a recent folder list.
- set the terminal working directory to the opened folder.
- file tree sidebar with expand and collapse, hidden files toggled off by default.
- skip noisy folders in the tree: `.git`, `node_modules`, `_site`, `.jekyll-cache`, `.next`, `dist`, `build`, `vendor`.
- one terminal session per window. start the user's login shell, fallback to `/bin/zsh`.
- terminal resize follows the window and sidebar width.
- warp style command composer at the bottom: type a command, press enter, write it to the active shell. supports history with up and down arrows. the primary quick action runs `opencode` in the current folder.
- when a full screen terminal app is active, like `opencode`, `vim`, or `htop`, hide the composer so the terminal gets the whole focus and raw keys go straight to the pty. bring the composer back when the app exits.
- refresh the file tree when files change on disk.
- clicking a file copies its relative path or opens it in the default editor. do not build a code editor yet.
- remember the last opened folder.

## shortcuts

- `cmd+o`: open folder
- `cmd+shift+o`: reopen last folder
- `cmd+backtick`: focus terminal
- `cmd+shift+p`: focus command input
- `cmd+k`: clear terminal after confirmation or leave it to the shell and opencode

do not steal shortcuts that terminal programs use while the terminal is focused.

## stack

write the whole app in rust. tauri 2 provides the desktop shell and native backend. leptos provides the frontend ui compiled to webassembly. no react and no typescript app code.

- app backend: rust with tauri 2.
- frontend ui: rust with `leptos` compiled to wasm.
- frontend build: `trunk` for local dev and static output, wired into `tauri.conf.json`.
- terminal process and pty: `portable-pty` crate in rust.
- file tree and directory watching: rust with `std::fs`, `serde`, and `notify`.
- folder picker: tauri dialog plugin from rust.
- state: rust owns the opened folder, terminal session, process handles, watcher, and ui state.
- terminal renderer: `xterm.js` with `@xterm/addon-fit` and `@xterm/addon-web-links`, loaded through a tiny `wasm-bindgen` bridge because xterm.js already handles ansi, colors, mouse events, and resize correctly.

all components, events, state, and tauri calls are rust. the only javascript is a small bridge file that mounts xterm.js into a dom element and exposes write, clear, fit, focus, and on-data callbacks to rust.

## backend api

```text
pick_folder() -> path | null
list_dir(path) -> tree node
watch_dir(path)
spawn_shell(cwd, cols, rows) -> session_id
write_pty(session_id, data)
resize_pty(session_id, cols, rows)
kill_pty(session_id)
pty_output event -> base64 bytes
pty_exit event -> code
```

## shell session details

- set `TERM=xterm-256color`.
- spawn the login shell so aliases, `PATH`, and the `opencode` cli work normally.
- set the initial `cwd` to the chosen folder.
- forward binary-safe bytes, not decoded strings.
- handle `SIGWINCH` on resize and call `fitAddon.fit()` after layout changes.
- support bracketed paste and copy and paste shortcuts.
- clean up the child process when the window closes.

## command composer details

- composer is a single line input with a prompt symbol, history button, and run button.
- pressing enter sends the command text plus carriage return to the active shell, then clears the input.
- keep history locally in memory for the session, persisted later if needed.
- show a small status hint for the current working directory and shell.
- hide the composer when `xterm.buffer.active.type === "alternate"` so full screen apps like `opencode` receive every key.
- never intercept keys while focus is inside the terminal.

## file tree details

- load one directory at a time when a folder expands. do not walk the whole repo at startup.
- sort folders first, then files, alphabetically.
- show git branch and dirty marker in the top bar if cheap to read.
- use a single watcher for the opened root and debounce refreshes.
- do not show a file editor in the mvp.

## project shape

```text
neema/
  Cargo.toml
  Trunk.toml
  tauri.conf.json
  package.json
  crates/
    ui/
      Cargo.toml
      index.html
      styles.css
      src/
        main.rs
        app.rs
        components/
          mod.rs
          file_tree.rs
          terminal_pane.rs
          command_composer.rs
        bridge/
          mod.rs
          xterm_bridge.js
        tauri_api.rs
  src-tauri/
    Cargo.toml
    src/
      main.rs
      pty.rs
      tree.rs
      watch.rs
    capabilities/default.json
```

## keep out of v1

- code editor
- git panel
- tabs and split panes
- plugin system
- themes and settings pages
- ai chat surface outside terminal
- cloud sync and accounts

## first build order

1. scaffold the tauri app with a leptos csr frontend and a two column layout.
2. spawn shell in rust and wire xterm.js through the wasm-bindgen bridge.
3. add folder picker and set pty cwd.
4. add lazy file tree.
5. add command input and the `opencode` quick button.
6. add file watcher refresh and recent folder memory.
7. polish resize, focus, copy and paste, cleanup, and packaging.

## engineering standards

build this like a real product, not a demo. fast, boring in the good way, easy to change, and hard to break.

### core rules

- simple beats clever. write the smallest code that solves the real problem.
- explicit beats implicit. name things for what they do, not what they are.
- one module, one reason to change. keep ui, pty, filesystem, and watcher separate.
- no premature abstraction. duplicate two small things before inventing a framework.
- handle errors as values. no `unwrap()` or `expect()` in production paths.
- never block the ui thread or the tauri command thread on filesystem walks or pty reads.
- measure before optimizing. keep the numbers written down after every change.
- leave the code cleaner than you found it, but do not refactor unrelated code in feature commits.
- write comments only for why, invariants, and tricky platform behavior. the code should explain what.
- keep dependencies few, active, and necessary. every new crate needs a reason.

### rust code quality

- use `cargo fmt` and `cargo clippy -- -D warnings` as a hard gate.
- enable strict lints in the workspace where they do not fight tauri or leptos macros.
- use `thiserror` for domain errors. map errors at the tauri boundary to small serializable payloads.
- keep public functions documented with `///` when their behavior is not obvious from the signature.
- avoid global mutable state. one app state struct owns the current folder, pty session, and watcher handle.
- use newtypes for ids and paths when plain strings become ambiguous.
- prefer iterators and clear `match` branches. avoid deeply nested `if let` chains.
- write unit tests beside modules with `#[cfg(test)]`.
- keep unsafe code at zero. if tauri or a platform crate forces it, isolate it and document why.
- use `tracing` for structured logs. never log environment variables or secrets.
- keep functions short enough to read in one screen. extract pure helpers for logic that needs tests.

### leptos frontend quality

- use signals and memos with clear ownership. avoid deriving global state in many places.
- keep xterm.js outside leptos reactive rendering. mount it once, update it through the bridge, never rerender it on every signal change.
- keep components presentational. business actions live in one `tauri_api.rs` or controller layer.
- avoid unnecessary clones in hot paths. use `Rc` or `StoredValue` only where the ownership model needs it.
- no `console.log` in committed code. use rust logging and browser devtools only during local debugging.
- all user visible strings live in one place if localization is added later. for v1, plain constants are fine.
- handle empty, loading, error, and disconnected states for every async surface.
- keyboard navigation and focus order must work without a mouse.
- respect `prefers-reduced-motion`. keep transitions short and functional.

### performance targets and rules

- cold start to usable terminal: ideally under 1 second on apple silicon.
- terminal keystroke echo: no artificial delay. write bytes immediately.
- pty output: batch small chunks at most once per animation frame or every 8ms so high output does not flood ipc.
- folder open: show the shell immediately, load the root file tree in parallel.
- file tree: load directories lazily on expand. never walk the whole repo at startup.
- huge directories: cap initial children at 500 and show a load more action instead of freezing.
- file watcher: debounce refresh events by 120 to 200ms and refresh only the affected directory.
- memory: release old file tree and watcher state when switching folders, and kill old pty sessions.
- release profile: enable lto, strip symbols, and optimize wasm with wasm-opt through trunk.
- verify startup, scrolling, resize, and large output with devtools performance tools before shipping.

### concurrency and lifecycle

- pty reader runs on a dedicated thread or blocking pool, never on the ui thread.
- pty writer accepts bytes and flushes immediately.
- resize events are coalesced with a single `requestAnimationFrame` on the frontend before calling the backend.
- switching folders cancels pending tree loads and watcher refreshes from the previous folder.
- closing the window kills the shell process tree and joins reader threads.
- if the shell exits, keep the window open with a clear exit message and a restart button.
- prevent duplicate spawns for the same window. one window, one active session in v1.
- guard against symlink loops and permission errors while walking files. a bad entry must not crash the tree.

### security and privacy

- no analytics, telemetry, accounts, or network calls in the app.
- strict content security policy in tauri config. load only local assets.
- allow filesystem tree reads only inside the opened folder after canonicalization.
- do not expose arbitrary filesystem commands to the webview. expose small typed commands only.
- use tauri capabilities with the minimum permissions needed.
- never shell out through string concatenation for app commands. user commands go straight to the pty by design.
- handle paths with spaces, unicode, newlines, and special characters correctly.

### error handling and states

- every tauri command returns `Result<T, AppError>`.
- show short human errors in a toast or status strip: folder missing, permission denied, shell failed to start, pty exited.
- recover from failed folder open by restoring the previous folder state.
- prevent actions while a folder is switching only when necessary. optimistic ui is fine for tree expand.
- terminal exit and errors should be visible but never block the file tree.
- log technical details for the developer, show plain language to the user.

### testing

- unit tests for tree filtering, sorting, ignore lists, path canonicalization, history behavior, and error mapping.
- integration test in rust that spawns a real pty, runs a simple command, reads output, resizes, and kills the child cleanly.
- component tests for leptos with `wasm-bindgen-test` for file tree toggles, composer submit, and empty states.
- manual matrix before release: empty folder, large repo, folder with spaces, folder with symlinks, permission denied folder, long command output, ctrl+c, copy and paste, window resize, closing while `opencode` is running.
- add one smoke test script for ci that runs fmt, clippy, cargo test, and the wasm build.

### ci and release

- ci steps: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, trunk wasm build, tauri build.
- keep a short `README.md` with dev commands, architecture map, and performance notes.
- commit messages should be direct, lowercase or conventional, and explain why.
- release bundles for macos arm64 first. add other targets only after the core is stable.

### definition of done

- fmt, clippy, and tests pass locally and in ci.
- app opens a folder in under a second and terminal input feels instant.
- opening a folder, typing a command, and launching `opencode` works without a mouse.
- file tree handles large repos and changes on disk without freezing.
- no crashes on bad paths, missing shells, large output, or closing mid process.
- no unused dependencies, dead code, or stray debug logs.
- the code reads cleanly from top to bottom and the next change is obvious.

## next step

if this matches what you want, i can scaffold the rust + tauri + leptos project and get the file tree, terminal, and `opencode` cli launcher working first.
