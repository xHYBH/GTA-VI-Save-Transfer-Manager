use crate::{
    backup,
    error::{AppError, Result},
    scanner::SaveEntry,
};
use std::{
    fs,
    path::{Path, PathBuf},
};
pub fn transfer(entries: &[SaveEntry], destination: &Path, emulator: &str) -> Result<PathBuf> {
    let selected: Vec<&SaveEntry> = entries.iter().filter(|e| e.selected).collect();
    if selected.is_empty() {
        return Err(AppError::User("No valid saves selected".into()));
    }
    if !destination.is_dir() {
        return Err(AppError::User(
            "Destination save folder is not a confirmed existing folder".into(),
        ));
    }
    let _backup = backup::backup(destination, emulator)?;
    let staging = destination.join(format!(".gta6-transfer-{}", std::process::id()));
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    fs::create_dir_all(&staging)?;
    let result = (|| {
        for e in selected {
            let slot = destination.join(crate::hash::slot_folder(&e.name));
            let next = next_version(&slot);
            let staged_slot = staging.join(crate::hash::slot_folder(&e.name));
            let v = staged_slot.join(format!("v{next}"));
            copy_version_tree(&e.folder, &v)?;
            let copied_data = fs::read(v.join("0"))?;
            if copied_data != e.data {
                return Err(AppError::User(format!(
                    "Transfer verification failed for {}: source data changed during copy",
                    e.name
                )));
            }
            fs::create_dir_all(&slot)?;
            let final_v = slot.join(format!("v{next}"));
            fs::rename(&v, final_v)?;
        }
        Ok::<(), AppError>(())
    })();
    let _ = fs::remove_dir_all(&staging);
    result.map(|_| destination.to_path_buf())
}

fn copy_version_tree(source: &Path, destination: &Path) -> Result<()> {
    if !source.is_dir() {
        return Err(AppError::User(format!(
            "Save version folder not found: {}",
            source.display()
        )));
    }
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let source_path = entry.path();
        let destination_path = destination.join(entry.file_name());
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            copy_version_tree(&source_path, &destination_path)?;
        } else if file_type.is_file() {
            fs::copy(&source_path, &destination_path)?;
        } else {
            return Err(AppError::User(format!(
                "Unsupported item in save version folder: {}",
                source_path.display()
            )));
        }
    }
    Ok(())
}

fn next_version(slot: &Path) -> u64 {
    fs::read_dir(slot)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            e.file_name()
                .to_string_lossy()
                .strip_prefix('v')
                .and_then(|x| x.parse::<u64>().ok())
        })
        .max()
        .unwrap_or(0)
        + 1
}

#[cfg(test)]
mod tests {
    use super::copy_version_tree;
    use std::{fs, path::PathBuf, time::SystemTime};

    #[test]
    fn copies_the_complete_save_version_without_rebuilding_files() {
        let unique = SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("gta6-transfer-test-{unique}"));
        let source = root.join("source/v1");
        let destination = root.join("destination/v2");
        fs::create_dir_all(source.join("metadata")).unwrap();
        fs::write(source.join("0"), b"original encrypted save bytes").unwrap();
        fs::write(source.join("1"), b"original header bytes").unwrap();
        fs::write(source.join("manifest"), b"original manifest bytes").unwrap();
        fs::write(source.join("metadata/extra"), b"original extra bytes").unwrap();

        copy_version_tree(&source, &destination).unwrap();

        let relative_files = ["0", "1", "manifest", "metadata/extra"];
        for relative in relative_files {
            assert_eq!(
                fs::read(source.join(relative)).unwrap(),
                fs::read(destination.join(relative)).unwrap(),
                "file {relative} was not copied byte-for-byte"
            );
        }
        let _ = fs::remove_dir_all(PathBuf::from(root));
    }
}
