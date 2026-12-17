// Keep the Windows release build free of the extra console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Err(error) = neema_lib::run() {
        eprintln!("neema failed to start: {error}");
        std::process::exit(1);
    }
}
