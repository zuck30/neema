# neema

neema is a small desktop workbench in rust: a visual studio code style black ide with an explorer, a multi-tab text editor with lightweight syntax coloring, and a real integrated terminal with a warp style command line. open a folder, edit files, and run any cli agent or tool in the terminal.

the frontend is rust compiled to wasm with leptos. the backend is rust with tauri 2, portable-pty, and notify. the only javascript is the small esbuild bundle that mounts xterm.js and forwards ipc calls.

## dev commands

```bash
npm install
npx tauri dev        # desktop app with trunk dev server
npm run dev          # trunk dev server only
npm run build        # build bridge and release wasm
npx tauri build      # package the desktop app
bash scripts/smoke.sh
```

`scripts/smoke.sh` runs the ci gate: `cargo fmt --all --check`, clippy for the workspace and wasm target, `cargo test --workspace`, the xterm bridge build, and `trunk build --release`.

## architecture map

- `crates/ui/` — leptos csr frontend in rust.
  - `src/app.rs` — shell layout and global shortcuts.
  - `src/store.rs` — one owned app store for folder, tabs, shell, terminal, history, and recent folders.
  - `src/tauri_api.rs` — typed tauri command and event wrappers.
  - `src/tree_state.rs` — lazy tree state, pagination, and visible row flattening.
  - `src/syntax.rs` — small tokenizer for common file types and plain text fallback.
  - `src/components/` — title bar, activity bar, explorer, editor tabs and code surface, terminal panel, composer, status bar, welcome, toast.
  - `src/bridge/` — wasm-bindgen calls plus `xterm_bridge.js`.
- `src-tauri/` — tauri backend in rust.
  - `src/commands.rs` — small typed commands, event payloads, folder validation.
  - `src/pty.rs` — login shell on a real pty, binary safe io, resize, batched output, clean shutdown.
  - `src/tree.rs` — lazy directory listing, sort, skip list, and 500 entry paging.
  - `src/files.rs` — utf-8 text read and write guarded by canonical root checks.
  - `src/watch.rs` — one recursive watcher with a 160ms debounce and affected folder events.
  - `src/state.rs` — root, session, watcher, and recent folder memory.
  - `src/error.rs` — domain errors mapped to small serializable payloads.
  - `src/pty.rs` integration test runs a real shell, command output, resize, and exit.
- `crates/ui/src/bridge/xterm_bridge.js` — mounts xterm.js once, forwards keystrokes as base64 bytes, reports resize and alternate screen state.

## shortcuts

- `⌘O` open folder
- `⌘⇧O` reopen last folder
- `⌘S` save active tab
- `⌘B` toggle explorer sidebar
- `⌘J` maximize or restore terminal panel
- `` ⌘` `` focus terminal
- `⌘⇧P` focus command input
- `⌘K` clear terminal when not in a full screen terminal app

full screen terminal programs such as `opencode`, `vim`, or `htop` switch xterm to the alternate buffer. the editor and command input hide automatically and raw keys go straight to the pty until the program exits.

## performance notes

- release wasm is about 0.95 mb after wasm-opt; the xterm bridge bundle is about 353 kb.
- pty output batches for at most 8ms or 256 kb before one ipc event; keystrokes are written immediately.
- filesystem polling is replaced by one recursive watcher debounced for 160ms; reads and writes run on blocking workers, not the ui thread.
- tree folders load only when expanded, cap each page at 500 children, and show a load more row.
- syntax coloring stops above 160 kb and the editor refuses files above 2 mi.
- xterm resize is coalesced with one requestAnimationFrame; sidebar, panel, and window size changes resize the pty.

## tests

- backend unit tests cover error mapping, path canonicalization, tree sorting and filtering, pagination, binary and size guards, recent folder persistence, and watcher path reduction.
- backend integration test spawns a real pty, runs a command, resizes, and exits cleanly.
- frontend unit tests cover command history, tree visible rows, cursor positions, and syntax tokenizers.
