use crate::{
    error::{AppError, Result},
    hash::sha256_hex,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    path::{Component, Path, PathBuf},
};

#[derive(Clone, Serialize, Deserialize)]
struct Item {
    path: String,
    sha256: String,
    size: u64,
}

#[derive(Serialize, Deserialize)]
struct Manifest {
    created_utc: String,
    emulator: String,
    files: Vec<Item>,
}

pub fn backups_dir() -> PathBuf {
    dirs_fallback().join("GTA VI Save Transfer").join("Backups")
}

pub fn backup(root: &Path, emulator: &str) -> Result<PathBuf> {
    if !root.is_dir() {
        return Err(AppError::User(
            "Cannot back up a folder that does not exist.".into(),
        ));
    }
    let base = backups_dir();
    fs::create_dir_all(&base)?;
    let dir = base.join(format!(
        "{}-{}-{}",
        Utc::now().format("%Y%m%d-%H%M%S"),
        Utc::now().timestamp_subsec_millis(),
        std::process::id()
    ));
    fs::create_dir(&dir)?;
    let mut items = Vec::new();
    if let Err(error) = copy_tree(root, root, &dir, &mut items) {
        let _ = fs::remove_dir_all(&dir);
        return Err(error);
    }
    let manifest = Manifest {
        created_utc: Utc::now().to_rfc3339(),
        emulator: emulator.into(),
        files: items,
    };
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)?;
    if let Err(error) = fs::write(dir.join("manifest.json"), manifest_bytes) {
        let _ = fs::remove_dir_all(&dir);
        return Err(error.into());
    }
    if let Err(error) = verify_backup_files(&dir, &manifest) {
        let _ = fs::remove_dir_all(&dir);
        return Err(error);
    }
    Ok(dir)
}

/// Restore only files listed in a verified backup manifest. Existing destination
/// files are moved aside first and restored if any commit operation fails.
fn verify_backup_files(backup_dir: &Path, manifest: &Manifest) -> Result<()> {
    for item in &manifest.files {
        let relative = safe_relative_path(&item.path)?;
        ensure_no_symlink_ancestors(backup_dir, &relative)?;
        let path = backup_dir.join(&relative);
        let metadata = fs::symlink_metadata(&path)?;
        if !metadata.is_file() || metadata.file_type().is_symlink() {
            return Err(AppError::User(format!(
                "Backup verification failed: {} is not a regular file.",
                item.path
            )));
        }
        let bytes = fs::read(&path)?;
        if bytes.len() as u64 != item.size || sha256_hex(&bytes) != item.sha256 {
            return Err(AppError::User(format!(
                "Backup verification failed for {}.",
                item.path
            )));
        }
    }
    Ok(())
}

pub fn restore(root: &Path, backup_dir: &Path, expected_emulator: &str) -> Result<PathBuf> {
    if !root.is_dir() || !backup_dir.is_dir() {
        return Err(AppError::User(
            "Choose an existing destination save folder and backup folder.".into(),
        ));
    }
    let root = root.canonicalize()?;
    validate_save_root(&root)?;
    let backup_dir = backup_dir.canonicalize()?;
    if root == backup_dir || root.starts_with(&backup_dir) || backup_dir.starts_with(&root) {
        return Err(AppError::User(
            "Backup and destination folders must be separate.".into(),
        ));
    }

    let manifest_path = backup_dir.join("manifest.json");
    let manifest_metadata = fs::symlink_metadata(&manifest_path)?;
    if !manifest_metadata.is_file() || manifest_metadata.file_type().is_symlink() {
        return Err(AppError::User(
            "Backup manifest is not a regular file.".into(),
        ));
    }
    let manifest: Manifest = serde_json::from_slice(&fs::read(&manifest_path)?)?;
    if manifest.emulator != expected_emulator {
        return Err(AppError::User(format!(
            "This backup belongs to {}, not the selected destination {}.",
            manifest.emulator, expected_emulator
        )));
    }
    let mut seen = HashSet::new();
    let mut verified = Vec::new();

    for item in &manifest.files {
        let relative = safe_relative_path(&item.path)?;
        if !seen.insert(relative.clone()) {
            return Err(AppError::User(
                "Backup manifest contains duplicate file paths.".into(),
            ));
        }
        ensure_no_symlink_ancestors(&backup_dir, &relative)?;
        let source = backup_dir.join(&relative);
        let metadata = fs::symlink_metadata(&source)?;
        if !metadata.is_file() || metadata.file_type().is_symlink() {
            return Err(AppError::User(format!(
                "Backup entry is not a regular file: {}",
                item.path
            )));
        }
        let bytes = fs::read(&source)?;
        if bytes.len() as u64 != item.size || sha256_hex(&bytes) != item.sha256.to_ascii_lowercase()
        {
            return Err(AppError::User(format!(
                "Backup integrity check failed for {}.",
                item.path
            )));
        }
        ensure_no_symlink_ancestors(&root, &relative)?;
        verified.push((relative, bytes));
    }

    // Preserve the current destination before attempting any restore operation.
    let safety_backup = backup(&root, expected_emulator)?;
    let staging = root.join(format!(
        ".gta6-restore-{}-{}",
        std::process::id(),
        Utc::now().timestamp_millis()
    ));
    fs::create_dir(&staging)?;
    let staged_root = staging.join("new");
    let rollback_root = staging.join("old");
    fs::create_dir(&staged_root)?;
    fs::create_dir(&rollback_root)?;

    let stage_result = (|| -> Result<()> {
        for (relative, bytes) in &verified {
            let staged = staged_root.join(relative);
            if let Some(parent) = staged.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(staged, bytes)?;
        }
        Ok(())
    })();
    if let Err(error) = stage_result {
        let _ = fs::remove_dir_all(&staging);
        return Err(error);
    }

    let mut committed: Vec<(PathBuf, Option<PathBuf>)> = Vec::new();
    let apply_result = (|| -> Result<()> {
        for (relative, _) in &verified {
            let target = root.join(relative);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            ensure_no_symlink_ancestors(&root, relative)?;
            let old = match fs::symlink_metadata(&target) {
                Ok(metadata) => {
                    if !metadata.is_file() || metadata.file_type().is_symlink() {
                        return Err(AppError::User(format!(
                            "Restore target is not a regular file: {}",
                            target.display()
                        )));
                    }
                    let old_path = rollback_root.join(relative);
                    if let Some(parent) = old_path.parent() {
                        fs::create_dir_all(parent)?;
                    }
                    fs::rename(&target, &old_path)?;
                    Some(old_path)
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(error) => return Err(error.into()),
            };

            let staged = staged_root.join(relative);
            if let Err(error) = fs::rename(&staged, &target) {
                if let Some(old_path) = &old {
                    let _ = fs::rename(old_path, &target);
                }
                return Err(AppError::User(format!(
                    "Could not commit restored file {}: {error}",
                    target.display()
                )));
            }
            committed.push((target, old));
        }
        Ok(())
    })();

    if let Err(error) = apply_result {
        rollback(&committed);
        let _ = fs::remove_dir_all(&staging);
        return Err(AppError::User(format!(
            "Restore failed and committed files were rolled back on a best-effort basis. Safety backup: {}. Cause: {error}",
            safety_backup.display()
        )));
    }

    let _ = fs::remove_dir_all(&staging);
    Ok(safety_backup)
}

fn validate_save_root(root: &Path) -> Result<()> {
    let expected = [
        crate::scanner::SCID,
        crate::scanner::USER,
        "saves",
        crate::scanner::TITLE_ID,
    ];
    let mut current = root;
    for name in expected {
        if current.file_name().and_then(|value| value.to_str()) != Some(name) {
            return Err(AppError::User(
                "Restore destination does not match the expected title/user/SCID save-folder structure.".into(),
            ));
        }
        current = current
            .parent()
            .ok_or_else(|| AppError::User("Invalid restore destination".into()))?;
    }
    Ok(())
}

fn rollback(committed: &[(PathBuf, Option<PathBuf>)]) {
    for (target, old) in committed.iter().rev() {
        let _ = fs::remove_file(target);
        if let Some(old_path) = old {
            let _ = fs::rename(old_path, target);
        }
    }
}

fn safe_relative_path(value: &str) -> Result<PathBuf> {
    if value.is_empty() || value.contains('\\') {
        return Err(AppError::User(
            "Backup manifest contains an unsafe path.".into(),
        ));
    }
    let path = Path::new(value);
    if path.is_absolute()
        || !path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
    {
        return Err(AppError::User(
            "Backup manifest contains an unsafe path.".into(),
        ));
    }
    Ok(path.to_path_buf())
}

fn ensure_no_symlink_ancestors(root: &Path, relative: &Path) -> Result<()> {
    let mut current = root.to_path_buf();
    let components: Vec<_> = relative.components().collect();
    for component in components.iter().take(components.len().saturating_sub(1)) {
        current.push(component.as_os_str());
        if current.exists() {
            let metadata = fs::symlink_metadata(&current)?;
            if metadata.file_type().is_symlink() || !metadata.is_dir() {
                return Err(AppError::User(format!(
                    "Unsafe restore path: {}",
                    current.display()
                )));
            }
        }
    }
    Ok(())
}

fn copy_tree(cur: &Path, root: &Path, dst: &Path, items: &mut Vec<Item>) -> Result<()> {
    for entry in fs::read_dir(cur)? {
        let entry = entry?;
        let path = entry.path();
        let relative = path
            .strip_prefix(root)
            .map_err(|_| AppError::User("Invalid backup path.".into()))?;
        let metadata = fs::symlink_metadata(&path)?;
        let target = dst.join(relative);
        if metadata.file_type().is_symlink() {
            return Err(AppError::User(format!(
                "Backup stopped: symbolic links are not followed ({})",
                path.display()
            )));
        }
        if metadata.is_dir() {
            fs::create_dir_all(&target)?;
            copy_tree(&path, root, dst, items)?;
        } else if metadata.is_file() {
            let bytes = fs::read(&path)?;
            fs::write(&target, &bytes)?;
            let manifest_path = relative
                .components()
                .map(|component| component.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            items.push(Item {
                path: manifest_path,
                sha256: sha256_hex(&bytes),
                size: bytes.len() as u64,
            });
        } else {
            return Err(AppError::User(format!(
                "Unsupported filesystem entry in backup: {}",
                path.display()
            )));
        }
    }
    Ok(())
}

fn dirs_fallback() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Documents")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_parent_and_absolute_paths() {
        assert!(safe_relative_path("../outside").is_err());
        assert!(safe_relative_path("/outside").is_err());
        assert!(safe_relative_path("folder\\..\\outside").is_err());
        assert!(safe_relative_path("slot/file").is_ok());
    }
}
