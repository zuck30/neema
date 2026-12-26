pub mod app;
pub mod bridge;
pub mod components;
pub mod diagnostics;
pub mod editor_assist;
pub mod file_icons;
pub mod fonts;
pub mod layout;
pub mod markdown;
pub mod nvchad_themes;
pub mod shortcuts;
pub mod store;
pub mod syntax;
pub mod tauri_api;
pub mod tree_state;
pub mod ui_state;
pub mod updater;

/// Mount the CSR app into the document body.
pub fn start() {
    console_error_panic_hook::set_once();
    tracing_wasm::set_as_global_default();
    leptos::mount::mount_to_body(app::App);
}
