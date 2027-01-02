use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const UPDATE_MANIFEST_URL: Option<&str> =
    Some("https://xhybh.github.io/GTA-VI-Save-Transfer-Manager/update-manifest.json");
static UPDATE_STARTED: AtomicBool = AtomicBool::new(false);

#[derive(serde::Deserialize)]
struct Manifest {
    version: String,
    url: String,
    sha256: String,
}

pub fn check_and_download() -> Result<String, String> {
    let Some(manifest_url) = UPDATE_MANIFEST_URL else {
        return Ok("Updates are disabled until the first GitHub release is published.".into());
    };
    let manifest: Manifest = ureq::get(manifest_url)
        .call()
        .map_err(|e| friendly_network_error("Update check failed", e))?
        .into_json()
        .map_err(|e| format!("Invalid update manifest: {e}"))?;
    if !is_newer_version(&manifest.version, CURRENT_VERSION) {
        return Ok(format!(
            "You already have the latest version ({CURRENT_VERSION})."
        ));
    }
    let response = ureq::get(&manifest.url)
        .call()
        .map_err(|e| friendly_network_error("Update download failed", e))?;
    let mut bytes = Vec::new();
    response
        .into_reader()
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Could not read update package: {e}"))?;
    let digest = hex_digest(&bytes);
    if digest != manifest.sha256.to_ascii_lowercase() {
        return Err("Update rejected: SHA-256 checksum does not match.".into());
    }
    let temp = std::env::temp_dir().join("gta6-save-transfer-update.zip");
    fs::write(&temp, bytes).map_err(|e| format!("Could not save update: {e}"))?;
    let exe = std::env::current_exe().map_err(|e| format!("Could not locate application: {e}"))?;
    Command::new(exe)
        .arg("--apply-update")
        .arg(&temp)
        .spawn()
        .map_err(|e| format!("Could not start updater: {e}"))?;
    UPDATE_STARTED.store(true, Ordering::SeqCst);
    Ok(format!(
        "Update {0} downloaded. The application will restart now.",
        manifest.version
    ))
}

pub fn was_update_started() -> bool {
    UPDATE_STARTED.load(Ordering::SeqCst)
}

pub fn apply_from_args(args: &[String]) -> Result<(), String> {
    let Some(zip_path) = args
        .windows(2)
        .find_map(|pair| (pair[0] == "--apply-update").then(|| PathBuf::from(&pair[1])))
    else {
        return Ok(());
    };
    thread::sleep(Duration::from_millis(900));
    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    let install_dir = current.parent().ok_or("Application directory not found")?;
    let staging = install_dir.join(".gta6-update-staging");
    if staging.exists() {
        fs::remove_dir_all(&staging).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(&staging).map_err(|e| e.to_string())?;
    let file = fs::File::open(&zip_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    archive.extract(&staging).map_err(|e| e.to_string())?;
    let replacement = find_exe(&staging).ok_or("Update package has no GTA-VI-Save-Transfer.exe")?;
    let backup = current.with_extension("exe.previous");
    let _ = fs::remove_file(&backup);
    fs::rename(&current, &backup).map_err(|e| e.to_string())?;
    fs::copy(replacement, &current).map_err(|e| e.to_string())?;
    let _ = fs::remove_file(&zip_path);
    let _ = fs::remove_dir_all(&staging);
    Command::new(&current).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

fn find_exe(root: &Path) -> Option<PathBuf> {
    if root
        .file_name()?
        .to_string_lossy()
        .eq_ignore_ascii_case("GTA-VI-Save-Transfer.exe")
    {
        return Some(root.to_path_buf());
    }
    for entry in fs::read_dir(root).ok()?.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_exe(&path) {
                return Some(found);
            }
        } else if path
            .file_name()
            .map(|n| {
                n.to_string_lossy()
                    .eq_ignore_ascii_case("GTA-VI-Save-Transfer.exe")
            })
            .unwrap_or(false)
        {
            return Some(path);
        }
    }
    None
}

fn hex_digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn is_newer_version(candidate: &str, current: &str) -> bool {
    let parse = |version: &str| {
        version
            .trim()
            .trim_start_matches('v')
            .split('.')
            .map(|part| part.parse::<u64>().unwrap_or(0))
            .collect::<Vec<_>>()
    };
    let candidate = parse(candidate);
    let current = parse(current);
    let length = candidate.len().max(current.len());
    (0..length)
        .map(|index| {
            (
                *candidate.get(index).unwrap_or(&0),
                *current.get(index).unwrap_or(&0),
            )
        })
        .find(|(remote, local)| remote != local)
        .is_some_and(|(remote, local)| remote > local)
}

fn friendly_network_error(prefix: &str, error: ureq::Error) -> String {
    let raw = error.to_string();
    if raw.contains("502") || raw.contains("503") || raw.contains("504") {
        return format!(
            "{prefix}: update server is temporarily unavailable. Please try again later."
        );
    }
    format!("{prefix}: network connection failed. Check your internet connection and try again.")
}
