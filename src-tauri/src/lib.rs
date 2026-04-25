mod cli;
mod commands;
mod config;
mod error;
mod fs_ops;

use commands::AppState;
use std::sync::Mutex;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let args = cli::parse_args();
    let initial_directory = args
        .initial_directory
        .map(|p| p.to_string_lossy().into_owned());

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_drag::init())
        .manage(AppState {
            initial_directory: Mutex::new(initial_directory),
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_directory,
            commands::create_symlink,
            commands::delete_symlink,
            commands::disable_symlink,
            commands::enable_symlink,
            commands::resolve_drop_path,
            commands::load_config,
            commands::save_config,
            commands::clear_config,
            commands::pick_directory,
            commands::rename_symlink,
            commands::open_in_file_manager,
            commands::validate_drag_out,
            commands::get_drag_icon_path,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
