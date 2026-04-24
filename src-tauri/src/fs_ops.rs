use crate::error::{AppError, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymlinkEntry {
    pub name: String,
    pub path: String,
    pub target: String,
    pub disabled: bool,
    pub broken: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DirectoryListing {
    pub path: String,
    pub active: Vec<SymlinkEntry>,
    pub disabled: Vec<SymlinkEntry>,
}

pub fn list_directory(_path: &str) -> Result<DirectoryListing> {
    Err(AppError::Other("not implemented".into()))
}

pub fn create_symlink(_dir: &str, _target: &str, _overwrite: bool) -> Result<SymlinkEntry> {
    Err(AppError::Other("not implemented".into()))
}

pub fn delete_symlink(_path: &str) -> Result<()> {
    Err(AppError::Other("not implemented".into()))
}

pub fn disable_symlink(_path: &str) -> Result<SymlinkEntry> {
    Err(AppError::Other("not implemented".into()))
}

pub fn enable_symlink(_path: &str) -> Result<SymlinkEntry> {
    Err(AppError::Other("not implemented".into()))
}

pub fn resolve_drop_path(_path: &str) -> Result<String> {
    Err(AppError::Other("not implemented".into()))
}
