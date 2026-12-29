use crate::{error::Result, hash::sha256_hex};
use chrono::Utc;
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
};
#[derive(Serialize)]
struct Item {
    path: String,
    sha256: String,
    size: u64,
}
#[derive(Serialize)]
struct Manifest {
    created_utc: String,
    emulator: String,
    files: Vec<Item>,
}
pub fn backup(root: &Path, emulator: &str) -> Result<PathBuf> {
    let base = dirs_fallback().join("GTA VI Save Transfer").join("Backups");
    fs::create_dir_all(&base)?;
    let dir = base.join(format!(
        "{}-{}",
        Utc::now().format("%Y%m%d-%H%M%S"),
        emulator
    ));
    fs::create_dir_all(&dir)?;
    let mut items = Vec::new();
    copy_tree(root, root, &dir, &mut items)?;
    fs::write(
        dir.join("manifest.json"),
        serde_json::to_vec_pretty(&Manifest {
            created_utc: Utc::now().to_rfc3339(),
            emulator: emulator.into(),
            files: items,
        })?,
    )?;
    Ok(dir)
}
fn copy_tree(cur: &Path, root: &Path, dst: &Path, items: &mut Vec<Item>) -> Result<()> {
    for e in fs::read_dir(cur)? {
        let e = e?;
        let p = e.path();
        let rel = p.strip_prefix(root).unwrap();
        let q = dst.join(rel);
        if e.file_type()?.is_dir() {
            fs::create_dir_all(&q)?;
            copy_tree(&p, root, dst, items)?
        } else {
            let b = fs::read(&p)?;
            fs::write(&q, &b)?;
            items.push(Item {
                path: rel.to_string_lossy().into(),
                sha256: sha256_hex(&b),
                size: b.len() as u64,
            });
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
