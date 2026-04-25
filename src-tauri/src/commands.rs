use crate::config::{self, Config};
use crate::error::AppError;
use crate::fs_ops::{self, DirectoryListing, SymlinkEntry};
use std::sync::Mutex;
use tauri::{Manager, State};

pub struct AppState {
    pub initial_directory: Mutex<Option<String>>,
}

#[tauri::command]
pub fn list_directory(path: String) -> Result<DirectoryListing, AppError> {
    fs_ops::list_directory(&path)
}

#[tauri::command]
pub fn create_symlink(
    dir: String,
    target: String,
    overwrite: bool,
    keep_both: bool,
    link_name: Option<String>,
) -> Result<SymlinkEntry, AppError> {
    fs_ops::create_symlink(&dir, &target, overwrite, keep_both, link_name.as_deref())
}

#[tauri::command]
pub fn delete_symlink(path: String) -> Result<(), AppError> {
    fs_ops::delete_symlink(&path)
}

#[tauri::command]
pub fn disable_symlink(path: String) -> Result<SymlinkEntry, AppError> {
    fs_ops::disable_symlink(&path)
}

#[tauri::command]
pub fn enable_symlink(path: String) -> Result<SymlinkEntry, AppError> {
    fs_ops::enable_symlink(&path)
}

#[tauri::command]
pub fn resolve_drop_path(path: String) -> Result<String, AppError> {
    fs_ops::resolve_drop_path(&path)
}

#[tauri::command]
pub fn load_config(state: State<'_, AppState>) -> Config {
    let mut cfg = config::load_config();
    let initial_dir = state.initial_directory.lock().unwrap();
    if let Some(dir) = initial_dir.as_deref() {
        cfg.last_directory = Some(dir.to_string());
    }
    cfg
}

#[tauri::command]
pub fn save_config(cfg: Config) -> Result<(), AppError> {
    config::save_config(&cfg).map_err(AppError::Io)
}

#[tauri::command]
pub fn clear_config() -> Result<(), AppError> {
    config::clear_config().map_err(AppError::Io)
}

#[tauri::command]
pub fn pick_directory(window: tauri::Window) -> Result<Option<String>, AppError> {
    // Implemented via tauri-plugin-dialog in the frontend;
    // this command exists as a fallback/server-side trigger if needed.
    let _ = window;
    Ok(None)
}

#[tauri::command]
pub fn rename_symlink(path: String, new_name: String, overwrite: bool) -> Result<SymlinkEntry, AppError> {
    fs_ops::rename_symlink(&path, &new_name, overwrite)
}

#[tauri::command]
pub fn validate_drag_out(paths: Vec<String>) -> Vec<String> {
    fs_ops::validate_drag_out(&paths)
}

#[tauri::command]
pub fn get_drag_icon_path(app: tauri::AppHandle) -> Result<String, AppError> {
    app.path()
        .resolve("icons/32x32.png", tauri::path::BaseDirectory::Resource)
        .map(|p| p.to_string_lossy().into_owned())
        .map_err(|e| AppError::Other(e.to_string()))
}

#[tauri::command]
pub fn open_in_file_manager(path: String) -> Result<(), AppError> {
    let p = std::path::Path::new(&path);
    let dir = if p.is_dir() {
        p.to_path_buf()
    } else {
        p.parent()
            .map(|d| d.to_path_buf())
            .unwrap_or_else(|| p.to_path_buf())
    };
    std::process::Command::new("xdg-open")
        .arg(&dir)
        .spawn()
        .map_err(AppError::Io)?;
    Ok(())
}
