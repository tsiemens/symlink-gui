use crate::error::{AppError, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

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

fn read_symlinks_in_dir(dir: &Path, disabled: bool) -> Vec<SymlinkEntry> {
    let mut entries = Vec::new();
    let Ok(read_dir) = fs::read_dir(dir) else {
        return entries;
    };
    for entry in read_dir.flatten() {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.file_type().is_symlink() {
            continue;
        }
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let Ok(link_target) = fs::read_link(&path) else {
            continue;
        };
        // Make target absolute without canonicalizing — target may not exist (broken link)
        let abs_target = if link_target.is_absolute() {
            link_target
        } else {
            dir.join(&link_target)
        };
        let broken = !path.exists(); // follows the symlink
        entries.push(SymlinkEntry {
            name,
            path: path.to_string_lossy().to_string(),
            target: abs_target.to_string_lossy().to_string(),
            disabled,
            broken,
        });
    }
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    entries
}

pub fn list_directory(path: &str) -> Result<DirectoryListing> {
    let dir = Path::new(path);
    if !dir.is_dir() {
        return Err(AppError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("not a directory: {path}"),
        )));
    }

    let active = read_symlinks_in_dir(dir, false);

    let disabled_dir = dir.join(".disabled-links");
    let disabled = if disabled_dir.is_dir() {
        read_symlinks_in_dir(&disabled_dir, true)
    } else {
        Vec::new()
    };

    Ok(DirectoryListing {
        path: path.to_string(),
        active,
        disabled,
    })
}

fn keep_both_name(dir: &Path, base_name: &str) -> String {
    let (stem, ext) = match base_name.rfind('.') {
        Some(i) if i > 0 => (&base_name[..i], &base_name[i..]),
        _ => (base_name, ""),
    };
    let disabled_dir = dir.join(".disabled-links");
    let mut n = 2u32;
    loop {
        let candidate = format!("{stem}-{n}{ext}");
        if fs::symlink_metadata(dir.join(&candidate)).is_err()
            && fs::symlink_metadata(disabled_dir.join(&candidate)).is_err()
        {
            return candidate;
        }
        n += 1;
    }
}

pub fn create_symlink(
    dir: &str,
    target: &str,
    overwrite: bool,
    keep_both: bool,
    link_name: Option<&str>,
) -> Result<SymlinkEntry> {
    let abs_target = fs::canonicalize(Path::new(target))?;

    let default_name = abs_target
        .file_name()
        .ok_or_else(|| AppError::Other("target has no file name".into()))?
        .to_string_lossy()
        .to_string();

    let base_name = link_name.map(|s| s.to_string()).unwrap_or(default_name);
    let dir_path = Path::new(dir);

    let name = if keep_both {
        keep_both_name(dir_path, &base_name)
    } else {
        base_name
    };

    let link_path = dir_path.join(&name);

    let disabled_path = dir_path.join(".disabled-links").join(&name);
    if fs::symlink_metadata(&disabled_path).is_ok() {
        return Err(AppError::Collision {
            existing_path: disabled_path.to_string_lossy().to_string(),
        });
    }

    if fs::symlink_metadata(&link_path).is_ok() {
        if !overwrite {
            return Err(AppError::Collision {
                existing_path: link_path.to_string_lossy().to_string(),
            });
        }
        let existing_meta = fs::symlink_metadata(&link_path)?;
        if existing_meta.is_dir() && !existing_meta.file_type().is_symlink() {
            fs::remove_dir_all(&link_path)?;
        } else {
            fs::remove_file(&link_path)?;
        }
    }

    std::os::unix::fs::symlink(&abs_target, &link_path)?;

    Ok(SymlinkEntry {
        name,
        path: link_path.to_string_lossy().to_string(),
        target: abs_target.to_string_lossy().to_string(),
        disabled: false,
        broken: false, // canonicalize succeeded so target exists
    })
}

fn timestamp_suffix() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis().to_string())
        .unwrap_or_else(|_| "0".to_string())
}

/// Returns `dest` unchanged if nothing exists there; otherwise appends a
/// millisecond timestamp to avoid data loss on name collision.
fn unique_dest(dest: &Path) -> PathBuf {
    if fs::symlink_metadata(dest).is_err() {
        return dest.to_path_buf();
    }
    let stem = dest
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let ext = dest
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    let parent = dest.parent().unwrap_or(Path::new("."));
    parent.join(format!("{stem}-{}{ext}", timestamp_suffix()))
}

pub fn disable_symlink(path: &str) -> Result<SymlinkEntry> {
    let src = Path::new(path);
    let meta = fs::symlink_metadata(src)?;
    if !meta.file_type().is_symlink() {
        return Err(AppError::Other(format!("{path} is not a symlink")));
    }

    let parent = src
        .parent()
        .ok_or_else(|| AppError::Other("path has no parent".into()))?;
    let disabled_dir = parent.join(".disabled-links");

    if let Ok(m) = fs::symlink_metadata(&disabled_dir) {
        if !m.is_dir() {
            return Err(AppError::Other(
                "'.disabled-links' already exists as a non-directory file".into(),
            ));
        }
    } else {
        fs::create_dir_all(&disabled_dir)?;
    }

    let name = src
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let dest = unique_dest(&disabled_dir.join(&name));

    fs::rename(src, &dest)?;

    let link_target = fs::read_link(&dest)?;
    let abs_target = if link_target.is_absolute() {
        link_target
    } else {
        disabled_dir.join(link_target)
    };
    let broken = !dest.exists();

    Ok(SymlinkEntry {
        name: dest
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string(),
        path: dest.to_string_lossy().to_string(),
        target: abs_target.to_string_lossy().to_string(),
        disabled: true,
        broken,
    })
}

pub fn enable_symlink(path: &str) -> Result<SymlinkEntry> {
    let src = Path::new(path);
    let meta = fs::symlink_metadata(src)?;
    if !meta.file_type().is_symlink() {
        return Err(AppError::Other(format!("{path} is not a symlink")));
    }

    let disabled_dir = src
        .parent()
        .ok_or_else(|| AppError::Other("path has no parent".into()))?;
    if disabled_dir
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        != Some(".disabled-links".into())
    {
        return Err(AppError::Other(
            "enable_symlink: path is not inside a .disabled-links directory".into(),
        ));
    }

    let active_dir = disabled_dir
        .parent()
        .ok_or_else(|| AppError::Other("disabled_dir has no parent".into()))?;
    let name = src
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let dest = unique_dest(&active_dir.join(&name));

    fs::rename(src, &dest)?;

    let link_target = fs::read_link(&dest)?;
    let abs_target = if link_target.is_absolute() {
        link_target
    } else {
        active_dir.join(link_target)
    };
    let broken = !dest.exists();

    Ok(SymlinkEntry {
        name: dest
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string(),
        path: dest.to_string_lossy().to_string(),
        target: abs_target.to_string_lossy().to_string(),
        disabled: false,
        broken,
    })
}

pub fn delete_symlink(path: &str) -> Result<()> {
    let p = Path::new(path);
    let meta = fs::symlink_metadata(p)?;
    if !meta.file_type().is_symlink() {
        return Err(AppError::Other(format!("{path} is not a symlink")));
    }
    fs::remove_file(p)?;
    Ok(())
}

pub fn resolve_drop_path(path: &str) -> Result<String> {
    let abs = fs::canonicalize(Path::new(path))?;
    Ok(abs.to_string_lossy().to_string())
}

/// Returns the subset of `paths` that exist and are symlinks on disk.
/// Non-symlink or missing paths are silently dropped. Empty input → empty output.
pub fn validate_drag_out(paths: &[String]) -> Vec<String> {
    paths
        .iter()
        .filter(|p| {
            fs::symlink_metadata(p.as_str())
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false)
        })
        .cloned()
        .collect()
}

pub fn rename_symlink(path: &str, new_name: &str, overwrite: bool) -> Result<SymlinkEntry> {
    let src = Path::new(path);
    let meta = fs::symlink_metadata(src)?;
    if !meta.file_type().is_symlink() {
        return Err(AppError::Other(format!("{path} is not a symlink")));
    }

    let trimmed = new_name.trim();
    if trimmed.is_empty() {
        return Err(AppError::Other("name cannot be empty".into()));
    }
    if trimmed == "." || trimmed == ".." {
        return Err(AppError::Other("name cannot be '.' or '..'".into()));
    }
    if trimmed.contains('/') || trimmed.contains('\0') {
        return Err(AppError::Other(
            "name cannot contain path separators or NUL".into(),
        ));
    }

    let parent = src
        .parent()
        .ok_or_else(|| AppError::Other("path has no parent".into()))?;
    let dest = parent.join(trimmed);

    let disabled = parent
        .file_name()
        .map(|n| n == ".disabled-links")
        .unwrap_or(false);

    // No-op: destination equals source
    if dest == src {
        let link_target = fs::read_link(src)?;
        let abs_target = if link_target.is_absolute() {
            link_target
        } else {
            parent.join(&link_target)
        };
        let broken = !src.exists();
        return Ok(SymlinkEntry {
            name: trimmed.to_string(),
            path: src.to_string_lossy().to_string(),
            target: abs_target.to_string_lossy().to_string(),
            disabled,
            broken,
        });
    }

    if fs::symlink_metadata(&dest).is_ok() {
        if !overwrite {
            return Err(AppError::Collision {
                existing_path: dest.to_string_lossy().to_string(),
            });
        }
        let existing_meta = fs::symlink_metadata(&dest)?;
        if existing_meta.is_dir() && !existing_meta.file_type().is_symlink() {
            fs::remove_dir_all(&dest)?;
        } else {
            fs::remove_file(&dest)?;
        }
    }

    fs::rename(src, &dest)?;

    let link_target = fs::read_link(&dest)?;
    let abs_target = if link_target.is_absolute() {
        link_target
    } else {
        parent.join(&link_target)
    };
    let broken = !dest.exists();

    Ok(SymlinkEntry {
        name: trimmed.to_string(),
        path: dest.to_string_lossy().to_string(),
        target: abs_target.to_string_lossy().to_string(),
        disabled,
        broken,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn make_real_file(dir: &Path, name: &str) -> PathBuf {
        let p = dir.join(name);
        fs::write(&p, b"").unwrap();
        p
    }

    fn make_symlink(link: &Path, target: &Path) {
        std::os::unix::fs::symlink(target, link).unwrap();
    }

    // ── list_directory ────────────────────────────────────────────────────

    #[test]
    fn list_shows_symlinks_as_active() {
        let tmp = TempDir::new().unwrap();
        let target = make_real_file(tmp.path(), "real.txt");
        let link = tmp.path().join("real.txt");
        // Don't create the link in the same dir as the target — use a separate links dir
        let links_dir = TempDir::new().unwrap();
        make_symlink(&links_dir.path().join("real.txt"), &target);

        let listing = list_directory(links_dir.path().to_str().unwrap()).unwrap();
        assert_eq!(listing.active.len(), 1);
        assert_eq!(listing.active[0].name, "real.txt");
        assert!(!listing.active[0].broken);
        assert!(!listing.active[0].disabled);
        let _ = link; // suppress unused warning
    }

    #[test]
    fn list_ignores_regular_files() {
        let tmp = TempDir::new().unwrap();
        make_real_file(tmp.path(), "file.txt");

        let listing = list_directory(tmp.path().to_str().unwrap()).unwrap();
        assert!(listing.active.is_empty());
        assert!(listing.disabled.is_empty());
    }

    #[test]
    fn list_detects_broken_symlink() {
        let tmp = TempDir::new().unwrap();
        let target = tmp.path().join("ghost.txt");
        let link = tmp.path().join("ghost_link.txt");
        // Create a symlink to a non-existent path
        std::os::unix::fs::symlink(&target, &link).unwrap();

        let listing = list_directory(tmp.path().to_str().unwrap()).unwrap();
        assert_eq!(listing.active.len(), 1);
        assert!(listing.active[0].broken);
    }

    #[test]
    fn list_reads_disabled_links() {
        let tmp = TempDir::new().unwrap();
        let target = make_real_file(tmp.path(), "real.txt");
        let disabled_dir = tmp.path().join(".disabled-links");
        fs::create_dir(&disabled_dir).unwrap();
        make_symlink(&disabled_dir.join("real.txt"), &target);

        let listing = list_directory(tmp.path().to_str().unwrap()).unwrap();
        assert!(listing.active.is_empty());
        assert_eq!(listing.disabled.len(), 1);
        assert!(listing.disabled[0].disabled);
    }

    #[test]
    fn list_sorted_alphabetically() {
        let tmp = TempDir::new().unwrap();
        let t1 = make_real_file(tmp.path(), "beta.txt");
        let t2 = make_real_file(tmp.path(), "alpha.txt");
        let links_dir = TempDir::new().unwrap();
        make_symlink(&links_dir.path().join("beta.txt"), &t1);
        make_symlink(&links_dir.path().join("alpha.txt"), &t2);

        let listing = list_directory(links_dir.path().to_str().unwrap()).unwrap();
        assert_eq!(listing.active[0].name, "alpha.txt");
        assert_eq!(listing.active[1].name, "beta.txt");
    }

    // ── create_symlink ────────────────────────────────────────────────────

    #[test]
    fn create_makes_symlink_listed_as_active() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "data.csv");
        let links_dir = TempDir::new().unwrap();

        let entry = create_symlink(
            links_dir.path().to_str().unwrap(),
            target.to_str().unwrap(),
            false,
            false,
            None,
        )
        .unwrap();

        assert_eq!(entry.name, "data.csv");
        assert!(!entry.broken);
        assert!(!entry.disabled);

        let listing = list_directory(links_dir.path().to_str().unwrap()).unwrap();
        assert_eq!(listing.active.len(), 1);
        assert_eq!(listing.active[0].name, "data.csv");
    }

    #[test]
    fn create_collision_without_overwrite_returns_error() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "dup.txt");
        let links_dir = TempDir::new().unwrap();

        create_symlink(
            links_dir.path().to_str().unwrap(),
            target.to_str().unwrap(),
            false,
            false,
            None,
        )
        .unwrap();

        let err = create_symlink(
            links_dir.path().to_str().unwrap(),
            target.to_str().unwrap(),
            false,
            false,
            None,
        )
        .unwrap_err();

        assert!(matches!(err, AppError::Collision { .. }));
    }

    #[test]
    fn create_collision_with_disabled_link_returns_error() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "dup.txt");
        let links_dir = TempDir::new().unwrap();
        let disabled_dir = links_dir.path().join(".disabled-links");
        fs::create_dir(&disabled_dir).unwrap();
        make_symlink(&disabled_dir.join("dup.txt"), &target);

        let err = create_symlink(
            links_dir.path().to_str().unwrap(),
            target.to_str().unwrap(),
            false,
            false,
            None,
        )
        .unwrap_err();

        assert!(matches!(err, AppError::Collision { .. }));
    }

    #[test]
    fn create_keep_both_skips_name_taken_in_disabled() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "data.txt");
        let links_dir = TempDir::new().unwrap();
        let disabled_dir = links_dir.path().join(".disabled-links");
        fs::create_dir(&disabled_dir).unwrap();
        // Pre-occupy "data.txt" in active and "data-2.txt" in disabled
        make_symlink(&links_dir.path().join("data.txt"), &target);
        make_symlink(&disabled_dir.join("data-2.txt"), &target);

        let entry = create_symlink(
            links_dir.path().to_str().unwrap(),
            target.to_str().unwrap(),
            false,
            true,
            None,
        )
        .unwrap();

        assert_eq!(entry.name, "data-3.txt");
    }

    #[test]
    fn create_keep_both_increments_suffix() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "data.txt");
        let links_dir = TempDir::new().unwrap();

        create_symlink(
            links_dir.path().to_str().unwrap(),
            target.to_str().unwrap(),
            false,
            false,
            None,
        )
        .unwrap();
        let entry = create_symlink(
            links_dir.path().to_str().unwrap(),
            target.to_str().unwrap(),
            false,
            true,
            None,
        )
        .unwrap();

        assert_eq!(entry.name, "data-2.txt");
        let listing = list_directory(links_dir.path().to_str().unwrap()).unwrap();
        assert_eq!(listing.active.len(), 2);
    }

    #[test]
    fn create_with_overwrite_replaces_existing() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "data.txt");
        let links_dir = TempDir::new().unwrap();

        create_symlink(
            links_dir.path().to_str().unwrap(),
            target.to_str().unwrap(),
            false,
            false,
            None,
        )
        .unwrap();
        let entry = create_symlink(
            links_dir.path().to_str().unwrap(),
            target.to_str().unwrap(),
            true,
            false,
            None,
        )
        .unwrap();

        assert_eq!(entry.name, "data.txt");
        let listing = list_directory(links_dir.path().to_str().unwrap()).unwrap();
        assert_eq!(listing.active.len(), 1);
    }

    // ── disable_symlink ───────────────────────────────────────────────────

    #[test]
    fn disable_moves_to_disabled_links() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "file.txt");
        let links_dir = TempDir::new().unwrap();
        let link = links_dir.path().join("file.txt");
        make_symlink(&link, &target);

        let entry = disable_symlink(link.to_str().unwrap()).unwrap();

        assert!(entry.disabled);
        assert!(!link.exists());
        let disabled_dir = links_dir.path().join(".disabled-links");
        assert!(
            disabled_dir.join("file.txt").exists() || {
                // entry name may have timestamp suffix if collision occurred
                fs::read_dir(&disabled_dir)
                    .unwrap()
                    .any(|e| e.unwrap().file_name().to_string_lossy().starts_with("file"))
            }
        );
    }

    #[test]
    fn disable_then_list_shows_in_disabled() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "link.txt");
        let links_dir = TempDir::new().unwrap();
        let link = links_dir.path().join("link.txt");
        make_symlink(&link, &target);

        disable_symlink(link.to_str().unwrap()).unwrap();

        let listing = list_directory(links_dir.path().to_str().unwrap()).unwrap();
        assert!(listing.active.is_empty());
        assert_eq!(listing.disabled.len(), 1);
    }

    // ── enable_symlink ────────────────────────────────────────────────────

    #[test]
    fn enable_moves_back_to_active() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "item.txt");
        let links_dir = TempDir::new().unwrap();
        let link = links_dir.path().join("item.txt");
        make_symlink(&link, &target);

        let disabled_entry = disable_symlink(link.to_str().unwrap()).unwrap();
        let active_entry = enable_symlink(&disabled_entry.path).unwrap();

        assert!(!active_entry.disabled);

        let listing = list_directory(links_dir.path().to_str().unwrap()).unwrap();
        assert_eq!(listing.active.len(), 1);
        assert!(listing.disabled.is_empty());
    }

    #[test]
    fn enable_rejects_path_outside_disabled_links() {
        let tmp = TempDir::new().unwrap();
        let target = make_real_file(tmp.path(), "file.txt");
        let link = tmp.path().join("link.txt");
        make_symlink(&link, &target);

        let err = enable_symlink(link.to_str().unwrap()).unwrap_err();
        assert!(matches!(err, AppError::Other(_)));
    }

    // ── delete_symlink ────────────────────────────────────────────────────

    #[test]
    fn delete_removes_symlink_leaves_target() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "keep.txt");
        let links_dir = TempDir::new().unwrap();
        let link = links_dir.path().join("keep.txt");
        make_symlink(&link, &target);

        delete_symlink(link.to_str().unwrap()).unwrap();

        assert!(!fs::symlink_metadata(&link).is_ok());
        assert!(target.exists());
    }

    #[test]
    fn delete_rejects_regular_file() {
        let tmp = TempDir::new().unwrap();
        let file = make_real_file(tmp.path(), "not_a_link.txt");

        let err = delete_symlink(file.to_str().unwrap()).unwrap_err();
        assert!(matches!(err, AppError::Other(_)));
    }

    // ── resolve_drop_path ─────────────────────────────────────────────────

    #[test]
    fn resolve_drop_path_returns_canonical_path() {
        let tmp = TempDir::new().unwrap();
        let real_file = make_real_file(tmp.path(), "actual.txt");

        let resolved = resolve_drop_path(real_file.to_str().unwrap()).unwrap();
        assert_eq!(Path::new(&resolved), fs::canonicalize(&real_file).unwrap());
    }

    #[test]
    fn resolve_drop_path_follows_symlink_to_target() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "real.txt");
        let links_dir = TempDir::new().unwrap();
        let link = links_dir.path().join("link.txt");
        make_symlink(&link, &target);

        let resolved = resolve_drop_path(link.to_str().unwrap()).unwrap();
        assert_eq!(Path::new(&resolved), fs::canonicalize(&target).unwrap());
    }

    // ── rename_symlink ────────────────────────────────────────────────────

    #[test]
    fn rename_succeeds_target_preserved() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "data.csv");
        let links_dir = TempDir::new().unwrap();
        let link = links_dir.path().join("data.csv");
        make_symlink(&link, &target);

        let entry = rename_symlink(link.to_str().unwrap(), "renamed.csv", false).unwrap();

        assert_eq!(entry.name, "renamed.csv");
        assert_eq!(entry.target, target.to_string_lossy());
        assert!(!entry.broken);
        assert!(!entry.disabled);
        assert!(!link.exists());
        assert!(links_dir.path().join("renamed.csv").exists());

        let listing = list_directory(links_dir.path().to_str().unwrap()).unwrap();
        assert_eq!(listing.active.len(), 1);
        assert_eq!(listing.active[0].name, "renamed.csv");
    }

    #[test]
    fn rename_noop_same_name_returns_entry() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "same.txt");
        let links_dir = TempDir::new().unwrap();
        let link = links_dir.path().join("same.txt");
        make_symlink(&link, &target);

        let entry = rename_symlink(link.to_str().unwrap(), "same.txt", false).unwrap();

        assert_eq!(entry.name, "same.txt");
        assert!(link.exists()); // file untouched
    }

    #[test]
    fn rename_collision_no_overwrite_returns_error() {
        let target_dir = TempDir::new().unwrap();
        let t1 = make_real_file(target_dir.path(), "a.txt");
        let t2 = make_real_file(target_dir.path(), "b.txt");
        let links_dir = TempDir::new().unwrap();
        make_symlink(&links_dir.path().join("a.txt"), &t1);
        make_symlink(&links_dir.path().join("b.txt"), &t2);

        let err =
            rename_symlink(links_dir.path().join("a.txt").to_str().unwrap(), "b.txt", false)
                .unwrap_err();

        assert!(matches!(err, AppError::Collision { .. }));
    }

    #[test]
    fn rename_overwrite_replaces_existing() {
        let target_dir = TempDir::new().unwrap();
        let t1 = make_real_file(target_dir.path(), "a.txt");
        let t2 = make_real_file(target_dir.path(), "b.txt");
        let links_dir = TempDir::new().unwrap();
        make_symlink(&links_dir.path().join("a.txt"), &t1);
        make_symlink(&links_dir.path().join("b.txt"), &t2);

        let entry =
            rename_symlink(links_dir.path().join("a.txt").to_str().unwrap(), "b.txt", true)
                .unwrap();

        assert_eq!(entry.name, "b.txt");
        let listing = list_directory(links_dir.path().to_str().unwrap()).unwrap();
        assert_eq!(listing.active.len(), 1);
        assert_eq!(listing.active[0].name, "b.txt");
    }

    #[test]
    fn rename_rejects_empty_name() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "x.txt");
        let links_dir = TempDir::new().unwrap();
        let link = links_dir.path().join("x.txt");
        make_symlink(&link, &target);

        assert!(matches!(
            rename_symlink(link.to_str().unwrap(), "", false),
            Err(AppError::Other(_))
        ));
        assert!(matches!(
            rename_symlink(link.to_str().unwrap(), "   ", false),
            Err(AppError::Other(_))
        ));
    }

    #[test]
    fn rename_rejects_dot_and_dotdot() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "x.txt");
        let links_dir = TempDir::new().unwrap();
        let link = links_dir.path().join("x.txt");
        make_symlink(&link, &target);

        assert!(matches!(
            rename_symlink(link.to_str().unwrap(), ".", false),
            Err(AppError::Other(_))
        ));
        assert!(matches!(
            rename_symlink(link.to_str().unwrap(), "..", false),
            Err(AppError::Other(_))
        ));
    }

    #[test]
    fn rename_rejects_slash_in_name() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "x.txt");
        let links_dir = TempDir::new().unwrap();
        let link = links_dir.path().join("x.txt");
        make_symlink(&link, &target);

        assert!(matches!(
            rename_symlink(link.to_str().unwrap(), "foo/bar", false),
            Err(AppError::Other(_))
        ));
    }

    #[test]
    fn rename_disabled_stays_in_disabled_links() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "file.txt");
        let links_dir = TempDir::new().unwrap();
        let link = links_dir.path().join("file.txt");
        make_symlink(&link, &target);

        let disabled_entry = disable_symlink(link.to_str().unwrap()).unwrap();
        let renamed =
            rename_symlink(&disabled_entry.path, "renamed.txt", false).unwrap();

        assert!(renamed.disabled);
        assert!(links_dir
            .path()
            .join(".disabled-links")
            .join("renamed.txt")
            .exists());
    }

    #[test]
    fn rename_non_symlink_errors() {
        let tmp = TempDir::new().unwrap();
        let file = make_real_file(tmp.path(), "regular.txt");

        assert!(matches!(
            rename_symlink(file.to_str().unwrap(), "other.txt", false),
            Err(AppError::Other(_))
        ));
    }

    // ── validate_drag_out ─────────────────────────────────────────────────

    #[test]
    fn validate_drag_out_accepts_symlinks() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "real.txt");
        let links_dir = TempDir::new().unwrap();
        let link = links_dir.path().join("link.txt");
        make_symlink(&link, &target);

        let result = validate_drag_out(&[link.to_str().unwrap().to_string()]);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], link.to_str().unwrap());
    }

    #[test]
    fn validate_drag_out_rejects_regular_files() {
        let tmp = TempDir::new().unwrap();
        let file = make_real_file(tmp.path(), "regular.txt");

        let result = validate_drag_out(&[file.to_str().unwrap().to_string()]);
        assert!(result.is_empty());
    }

    #[test]
    fn validate_drag_out_rejects_missing_paths() {
        let result = validate_drag_out(&["/nonexistent/path/ghost.txt".to_string()]);
        assert!(result.is_empty());
    }

    #[test]
    fn validate_drag_out_filters_mixed_list() {
        let target_dir = TempDir::new().unwrap();
        let target = make_real_file(target_dir.path(), "real.txt");
        let links_dir = TempDir::new().unwrap();
        let link = links_dir.path().join("link.txt");
        make_symlink(&link, &target);
        let regular = make_real_file(links_dir.path(), "regular.txt");

        let result = validate_drag_out(&[
            link.to_str().unwrap().to_string(),
            regular.to_str().unwrap().to_string(),
            "/nonexistent".to_string(),
        ]);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], link.to_str().unwrap());
    }

    #[test]
    fn validate_drag_out_empty_input_returns_empty() {
        let result = validate_drag_out(&[]);
        assert!(result.is_empty());
    }
}
