pub mod agent;
pub mod assets;
pub mod commands;
pub mod error;
pub mod file_index;
pub mod files;
pub mod git;
pub mod paths;
pub mod pty;
pub mod search;
pub mod state;
pub mod tree;
pub mod wallpaper;
pub mod watch;

use tauri::{Manager, RunEvent, WindowEvent};

use crate::state::AppState;

/// Start the Tauri app and wire cleanup to window close and process exit.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("neema=info"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .try_init();

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .register_uri_scheme_protocol(assets::SCHEME, |context, request| {
            assets::serve(context.app_handle(), &request)
        })
        .setup(|app| {
            let config_path = app
                .path()
                .app_config_dir()
                .ok()
                .map(|dir| dir.join("state.json"));
            app.manage(AppState::new(config_path));
            Ok(())
        })
        .on_window_event(|window, event| {
            if matches!(
                event,
                WindowEvent::CloseRequested { .. } | WindowEvent::Destroyed
            ) {
                if let Some(state) = window.try_state::<AppState>() {
                    state.shutdown();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::pick_folder,
            commands::open_folder,
            commands::git_status,
            commands::list_dir,
            commands::list_workspace_files,
            commands::search_files,
            commands::replace_files,
            commands::read_file,
            commands::write_file,
            commands::create_entry,
            commands::rename_entry,
            commands::terminal_agent,
            commands::get_bootstrap,
            commands::spawn_shell,
            commands::write_pty,
            commands::resize_pty,
            commands::kill_pty,
            commands::pick_wallpaper,
            commands::get_wallpaper,
            commands::commit_wallpaper,
            commands::discard_wallpaper,
        ])
        .build(tauri::generate_context!())?;

    app.run(|app_handle, event| {
        if let RunEvent::Exit = event {
            if let Some(state) = app_handle.try_state::<AppState>() {
                state.shutdown();
            }
        }
    });
    Ok(())
}
