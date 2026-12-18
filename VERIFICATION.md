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

# manual resize checklist

- drag the vertical handle: explorer width follows the pointer and clamps at 180px and 480px.
- drag the horizontal handle: panel height follows the pointer and clamps at 120px and 70% of viewport height.
- reload the app: explorer width and panel height are restored from `neema.layout.v1`.
- press `⌘B`: explorer and vertical handle hide and return with the previous width preserved.
- press `⌘J`: panel toggles full height and returns with the previous height preserved.
- shrink the window: panel height reclamps to 70% of the new viewport height.
- double click either handle: that dimension resets to its default.
- focus a handle and use arrow keys, home, and end: the matching dimension moves by 8px steps or jumps to limits.
- type `exit` in the terminal: the app window closes instead of showing a restart overlay.
- open an image, video, or audio file from the explorer: it previews in an editor tab and is served only from inside the opened folder.

# known notes

- embedded frontend assets are rebuilt whenever `crates/ui/dist` changes because `src-tauri/build.rs` emits rerun-if-changed for the dist directory and index.html.

# notes

- the tauri `app.security.csp` header is currently omitted because WKWebView on macOS 26 terminates the web content process when it is present; the app still loads only local bundled assets and the scoped `neema-asset` protocol.
