use crate::{
    backup,
    error::{AppError, Result},
    scanner::SaveEntry,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Copies selected saves into a confirmed runner save root.
///
/// All output is prepared in a private staging directory on the destination
/// filesystem. Final directories are committed with rename; if any commit
/// fails, already committed versions are removed again. The destination is
/// backed up before staging starts and the source is never opened for writing.
pub fn transfer(
    entries: &[SaveEntry],
    source_path: &Path,
    destination: &Path,
    emulator: &str,
) -> Result<PathBuf> {
    let selected: Vec<&SaveEntry> = entries.iter().filter(|entry| entry.selected).collect();
    if selected.is_empty() {
        return Err(AppError::User("No valid saves selected".into()));
    }

    validate_save_root(source_path, "Source")?;
    validate_save_root(destination, "Destination")?;
    let source = source_path.canonicalize()?;
    let destination = destination.canonicalize()?;
    validate_save_root(&source, "Resolved source")?;
    validate_save_root(&destination, "Resolved destination")?;
    if roots_overlap(&source, &destination) {
        return Err(AppError::User(
            "Transfer blocked: source and destination folders overlap. Choose two separate save roots.".into(),
        ));
    }

    for entry in &selected {
        if !safe_slot_name(&entry.name) {
            return Err(AppError::User(format!(
                "Unsafe save slot name: {}",
                entry.name
            )));
        }
        let entry_root = source_root(entry)?.canonicalize()?;
        if entry_root != source {
            return Err(AppError::User(
                "Selected saves do not all belong to the same source folder.".into(),
            ));
        }
        let source_file = entry.folder.join("0");
        let source_metadata = fs::symlink_metadata(&source_file)?;
        if !source_metadata.is_file() || source_metadata.file_type().is_symlink() {
            return Err(AppError::User(format!(
                "Source save {} is not a regular file.",
                entry.name
            )));
        }
        let current_data = fs::read(&source_file)?;
        if current_data != entry.data {
            return Err(AppError::User(format!(
                "Source save {} changed after scanning. Scan again before transferring.",
                entry.name
            )));
        }
        if entry.data.len() < 0x170 {
            return Err(AppError::User(format!(
                "Save {} is too short to transfer safely.",
                entry.name
            )));
        }
    }

    // A backup is completed before creating any temporary data in the destination.
    let backup_path = backup::backup(&destination, emulator)?;
    let staging = unique_staging_path(&destination);
    fs::create_dir(&staging)?;

    let mut planned: Vec<(PathBuf, PathBuf, bool)> = Vec::new();
    let prepare_result = (|| -> Result<()> {
        for entry in &selected {
            let slot_name = crate::hash::slot_folder(&entry.name);
            let slot = destination.join(&slot_name);
            let slot_exists = slot.exists();
            if slot_exists {
                let metadata = fs::symlink_metadata(&slot)?;
                if !metadata.is_dir() || metadata.file_type().is_symlink() {
                    return Err(AppError::User(format!(
                        "Destination slot is not a normal directory: {}",
                        slot.display()
                    )));
                }
            }
            let next = next_version(&slot)?;
            let version_name = format!("v{next}");
            let staged_version = staging.join(&entry.name).join(&version_name);
            fs::create_dir_all(&staged_version)?;
            fs::write(staged_version.join("0"), &entry.data)?;
            fs::write(staged_version.join("1"), build_header(&entry.data))?;
            fs::write(staged_version.join("manifest"), build_manifest(&entry.name))?;
            planned.push((staged_version, slot.join(version_name), !slot_exists));
        }
        Ok(())
    })();

    if let Err(error) = prepare_result {
        let _ = fs::remove_dir_all(&staging);
        return Err(error);
    }

    let mut committed: Vec<PathBuf> = Vec::new();
    let mut created_slots: Vec<PathBuf> = Vec::new();
    let commit_result = (|| -> Result<()> {
        for (staged, final_path, create_slot) in &planned {
            let slot = final_path
                .parent()
                .ok_or_else(|| AppError::User("Invalid destination slot".into()))?;
            if *create_slot && !slot.exists() {
                fs::create_dir(slot)?;
                created_slots.push(slot.to_path_buf());
            }
            if final_path.exists() {
                return Err(AppError::User(format!(
                    "Transfer stopped because the destination already exists: {}",
                    final_path.display()
                )));
            }
            fs::rename(staged, final_path)?;
            committed.push(final_path.clone());
        }
        Ok(())
    })();

    if let Err(error) = commit_result {
        for path in committed.iter().rev() {
            let _ = fs::remove_dir_all(path);
        }
        for slot in created_slots.iter().rev() {
            let _ = fs::remove_dir(slot);
        }
        let _ = fs::remove_dir_all(&staging);
        return Err(AppError::User(format!(
            "Transfer failed and committed files were rolled back on a best-effort basis. A destination backup was saved at {}. Cause: {error}",
            backup_path.display()
        )));
    }

    let _ = fs::remove_dir_all(&staging);
    Ok(backup_path)
}

fn validate_save_root(path: &Path, label: &str) -> Result<()> {
    if !path.is_dir() {
        return Err(AppError::User(format!(
            "{label} must be an existing confirmed save folder."
        )));
    }
    let expected = [
        crate::scanner::SCID,
        crate::scanner::USER,
        "saves",
        crate::scanner::TITLE_ID,
    ];
    let mut current = path;
    for name in expected {
        if current.file_name().and_then(|value| value.to_str()) != Some(name) {
            return Err(AppError::User(format!(
                "{label} does not match the expected title/user/SCID save-folder structure."
            )));
        }
        current = current
            .parent()
            .ok_or_else(|| AppError::User("Invalid destination path".into()))?;
    }
    Ok(())
}

fn roots_overlap(source: &Path, destination: &Path) -> bool {
    source == destination || source.starts_with(destination) || destination.starts_with(source)
}

fn source_root(entry: &SaveEntry) -> Result<PathBuf> {
    entry
        .folder
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .ok_or_else(|| AppError::User("Could not identify the source save root.".into()))
}

fn safe_slot_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

fn unique_staging_path(destination: &Path) -> PathBuf {
    destination.join(format!(
        ".gta6-transfer-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ))
}

fn next_version(slot: &Path) -> Result<u64> {
    let mut highest = 0u64;
    if !slot.exists() {
        return Ok(1);
    }
    for entry in fs::read_dir(slot)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        if let Some(value) = entry
            .file_name()
            .to_str()
            .and_then(|name| name.strip_prefix('v'))
        {
            if let Ok(version) = value.parse::<u64>() {
                highest = highest.max(version);
            }
        }
    }
    highest
        .checked_add(1)
        .ok_or_else(|| AppError::User("Save version number overflow".into()))
}

fn build_manifest(name: &str) -> Vec<u8> {
    let mut output = Vec::new();
    for value in [name, name, "Save Game Data", "Save Game Header"] {
        output.extend_from_slice(&(value.len() as u32).to_le_bytes());
        output.extend_from_slice(value.as_bytes());
    }
    output
}

fn build_header(data: &[u8]) -> Vec<u8> {
    let mut header = vec![0; 0x128];
    header[0..4].copy_from_slice(&6u32.to_le_bytes());
    header[4..8].copy_from_slice(&(data.len() as u32).to_le_bytes());
    header[0x10..0x18].copy_from_slice(&data[0x20..0x28]);
    header[0x18..0x1c].copy_from_slice(&data[0x154..0x158]);
    header[0x1c..0x20].copy_from_slice(&data[0x18..0x1c]);
    header[0x20..0x24].copy_from_slice(&data[0x1c..0x20]);
    header[0x24..0x124].copy_from_slice(&data[0x28..0x128]);
    let mut checksum = 0;
    for (start, end) in [
        (0x10, 0x18),
        (0x24, 0x124),
        (0x18, 0x1c),
        (0x1c, 0x20),
        (0x20, 0x24),
        (8, 0xc),
    ] {
        checksum = crate::hash::joaat_signed(&header[start..end], checksum);
    }
    header[0xc..0x10].copy_from_slice(&checksum.to_le_bytes());
    header
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_names_reject_path_separators_and_traversal() {
        assert!(safe_slot_name("SARC0015"));
        assert!(!safe_slot_name("../SARC0015"));
        assert!(!safe_slot_name("SARC/0015"));
        assert!(!safe_slot_name(""));
    }

    #[test]
    fn staging_paths_are_unique() {
        let root = std::env::temp_dir();
        assert_ne!(unique_staging_path(&root), unique_staging_path(&root));
    }

    #[test]
    fn overlapping_roots_are_rejected() {
        let source = Path::new("/tmp/game/source");
        assert!(roots_overlap(source, source));
        assert!(roots_overlap(source, Path::new("/tmp/game/source/nested")));
        assert!(roots_overlap(source, Path::new("/tmp/game")));
        assert!(!roots_overlap(source, Path::new("/tmp/other")));
    }
}
