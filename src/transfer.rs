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
            fs::create_dir_all(&slot)?;
            let next = next_version(&slot);
            let v = staging.join(&e.name).join(format!("v{next}"));
            fs::create_dir_all(&v)?;
            fs::write(v.join("0"), &e.data)?;
            fs::write(v.join("1"), build_header(&e.data))?;
            fs::write(v.join("manifest"), build_manifest(&e.name))?;
            let final_v = slot.join(format!("v{next}"));
            fs::rename(&v, final_v)?;
        }
        Ok::<(), AppError>(())
    })();
    let _ = fs::remove_dir_all(&staging);
    result.map(|_| destination.to_path_buf())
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
fn build_manifest(n: &str) -> Vec<u8> {
    let mut o = Vec::new();
    for s in [n, n, "Save Game Data", "Save Game Header"] {
        o.extend_from_slice(&(s.len() as u32).to_le_bytes());
        o.extend_from_slice(s.as_bytes());
    }
    o
}
fn build_header(f0: &[u8]) -> Vec<u8> {
    let mut f = vec![0; 0x128];
    f[0..4].copy_from_slice(&6u32.to_le_bytes());
    f[4..8].copy_from_slice(&(f0.len() as u32).to_le_bytes());
    f[0x10..0x18].copy_from_slice(&f0[0x20..0x28]);
    f[0x18..0x1c].copy_from_slice(&f0[0x154..0x158]);
    f[0x1c..0x20].copy_from_slice(&f0[0x18..0x1c]);
    f[0x20..0x24].copy_from_slice(&f0[0x1c..0x20]);
    f[0x24..0x124].copy_from_slice(&f0[0x28..0x128]);
    let mut h = 0;
    for (a, b) in [
        (0x10, 0x18),
        (0x24, 0x124),
        (0x18, 0x1c),
        (0x1c, 0x20),
        (0x20, 0x24),
        (8, 0xc),
    ] {
        h = crate::hash::joaat_signed(&f[a..b], h)
    }
    f[0xc..0x10].copy_from_slice(&h.to_le_bytes());
    f
}
