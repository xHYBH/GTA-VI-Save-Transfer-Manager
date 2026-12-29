use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
#[cfg(feature = "experimental-preview")]
pub const UPDATE_MANIFEST_URL: Option<&str> = None;
#[cfg(not(feature = "experimental-preview"))]
pub const UPDATE_MANIFEST_URL: Option<&str> =
    Some("https://xhybh.github.io/GTA-VI-Save-Transfer-Manager/update-manifest.json");
static UPDATE_STARTED: AtomicBool = AtomicBool::new(false);
const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
const MAX_PACKAGE_BYTES: u64 = 512 * 1024 * 1024;
const MAX_EXECUTABLE_BYTES: u64 = 256 * 1024 * 1024;
const EXPECTED_ASSET: &str = "GTA-VI-Save-Transfer-Windows-x64.zip";
const EXPECTED_EXE: &str = "GTA-VI-Save-Transfer.exe";

#[derive(serde::Deserialize)]
struct Manifest {
    version: String,
    url: String,
    sha256: String,
}

pub fn check_and_download() -> Result<String, String> {
    #[cfg(not(target_os = "windows"))]
    {
        return Ok(
            "Automatic updates are disabled on this platform. Use the official platform release."
                .into(),
        );
    }
    #[cfg(target_os = "windows")]
    {
        let Some(manifest_url) = UPDATE_MANIFEST_URL else {
            return Ok("Automatic updates are disabled in this experimental preview build.".into());
        };
        let response = ureq::get(manifest_url)
            .call()
            .map_err(|error| friendly_network_error("Update check failed", error))?;
        let mut bytes = Vec::new();
        response
            .into_reader()
            .take(MAX_MANIFEST_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| format!("Could not read update manifest: {error}"))?;
        if bytes.len() as u64 > MAX_MANIFEST_BYTES {
            return Err("Update manifest is unexpectedly large.".into());
        }
        let manifest: Manifest = serde_json::from_slice(&bytes)
            .map_err(|error| format!("Invalid update manifest: {error}"))?;
        validate_manifest(&manifest)?;
        if !is_newer_version(&manifest.version, CURRENT_VERSION) {
            return Ok(format!(
                "You already have the latest version ({CURRENT_VERSION})."
            ));
        }

        let response = ureq::get(&manifest.url)
            .call()
            .map_err(|error| friendly_network_error("Update download failed", error))?;
        let mut package = Vec::new();
        response
            .into_reader()
            .take(MAX_PACKAGE_BYTES + 1)
            .read_to_end(&mut package)
            .map_err(|error| format!("Could not read update package: {error}"))?;
        if package.len() as u64 > MAX_PACKAGE_BYTES {
            return Err("Update package exceeds the 512 MiB safety limit.".into());
        }
        if hex_digest(&package) != manifest.sha256.to_ascii_lowercase() {
            return Err("Update rejected: SHA-256 checksum does not match.".into());
        }

        let temp = std::env::temp_dir().join(format!("gta6-update-{}.zip", std::process::id()));
        fs::write(&temp, package).map_err(|error| format!("Could not save update: {error}"))?;
        let exe = std::env::current_exe()
            .map_err(|error| format!("Could not locate application: {error}"))?;
        Command::new(exe)
            .arg("--apply-update")
            .arg(&temp)
            .spawn()
            .map_err(|error| format!("Could not start updater: {error}"))?;
        UPDATE_STARTED.store(true, Ordering::SeqCst);
        Ok(format!(
            "Update {} verified and downloaded. The application will restart now.",
            manifest.version
        ))
    }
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

    #[cfg(not(target_os = "windows"))]
    {
        let _ = zip_path;
        return Err("The automatic updater is Windows-only.".into());
    }
    #[cfg(target_os = "windows")]
    {
        let current = std::env::current_exe().map_err(|error| error.to_string())?;
        let install_dir = current.parent().ok_or("Application directory not found")?;
        let staging = install_dir.join(format!(".gta6-update-staging-{}", std::process::id()));
        if staging.exists() {
            fs::remove_dir_all(&staging).map_err(|error| error.to_string())?;
        }
        fs::create_dir(&staging).map_err(|error| error.to_string())?;

        let extracted = extract_expected_executable(&zip_path, &staging)?;
        let staged_exe = staging.join("replacement.exe");
        fs::rename(extracted, &staged_exe).map_err(|error| error.to_string())?;

        let backup = current.with_file_name(format!(
            "GTA-VI-Save-Transfer.exe.previous-{}",
            CURRENT_VERSION
        ));
        let mut renamed = false;
        for _ in 0..120 {
            match fs::rename(&current, &backup) {
                Ok(()) => {
                    renamed = true;
                    break;
                }
                Err(_) => thread::sleep(Duration::from_millis(250)),
            }
        }
        if !renamed {
            let _ = fs::remove_dir_all(&staging);
            return Err(
                "The application is still in use; updater could not replace it safely.".into(),
            );
        }

        if let Err(error) = fs::rename(&staged_exe, &current) {
            let _ = fs::rename(&backup, &current);
            let _ = fs::remove_dir_all(&staging);
            return Err(format!(
                "Could not install update; previous executable restored: {error}"
            ));
        }

        if let Err(error) = Command::new(&current).spawn() {
            let _ = fs::remove_file(&current);
            let _ = fs::rename(&backup, &current);
            let _ = fs::remove_dir_all(&staging);
            return Err(format!(
                "Updated application did not start; previous executable restored: {error}"
            ));
        }

        let _ = fs::remove_file(&zip_path);
        let _ = fs::remove_dir_all(&staging);
        Ok(())
    }
}

#[cfg(target_os = "windows")]
fn extract_expected_executable(zip_path: &Path, staging: &Path) -> Result<PathBuf, String> {
    let file = fs::File::open(zip_path).map_err(|error| error.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|error| error.to_string())?;
    let mut found = None;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|error| error.to_string())?;
        let Some(enclosed) = entry.enclosed_name() else {
            return Err("Update ZIP contains an unsafe path.".into());
        };
        let is_expected = entry.is_file()
            && enclosed.components().count() == 1
            && enclosed.file_name().and_then(|name| name.to_str()) == Some(EXPECTED_EXE);
        if is_expected {
            if found.is_some() {
                return Err("Update ZIP contains duplicate application executables.".into());
            }
            if entry.size() > MAX_EXECUTABLE_BYTES {
                return Err("Update executable exceeds the 256 MiB safety limit.".into());
            }
            let target = staging.join(EXPECTED_EXE);
            let mut output = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&target)
                .map_err(|error| error.to_string())?;
            let copied = std::io::copy(&mut entry.take(MAX_EXECUTABLE_BYTES + 1), &mut output)
                .map_err(|error| error.to_string())?;
            if copied > MAX_EXECUTABLE_BYTES {
                let _ = fs::remove_file(&target);
                return Err("Update executable exceeds the 256 MiB safety limit.".into());
            }
            output.flush().map_err(|error| error.to_string())?;
            found = Some(target);
        }
    }
    found.ok_or_else(|| format!("Update ZIP does not contain {EXPECTED_EXE}"))
}

fn validate_manifest(manifest: &Manifest) -> Result<(), String> {
    if version_tuple(&manifest.version).is_none() {
        return Err("Update manifest contains an invalid release version.".into());
    }
    let expected_url = format!(
        "https://github.com/xHYBH/GTA-VI-Save-Transfer-Manager/releases/download/v{}/{}",
        manifest.version, EXPECTED_ASSET
    );
    if manifest.url != expected_url {
        return Err("Update manifest points to an unexpected download URL.".into());
    }
    if manifest.sha256.len() != 64 || !manifest.sha256.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err("Update manifest contains an invalid SHA-256 digest.".into());
    }
    Ok(())
}

fn version_tuple(value: &str) -> Option<(u64, u64, u64)> {
    let parts: Vec<_> = value.split('.').collect();
    if parts.len() != 3
        || parts.iter().any(|part| {
            part.is_empty()
                || (part.len() > 1 && part.starts_with('0'))
                || !part.bytes().all(|b| b.is_ascii_digit())
        })
    {
        return None;
    }
    Some((
        parts[0].parse().ok()?,
        parts[1].parse().ok()?,
        parts[2].parse().ok()?,
    ))
}

fn is_newer_version(candidate: &str, current: &str) -> bool {
    match (version_tuple(candidate), version_tuple(current)) {
        (Some(candidate), Some(current)) => candidate > current,
        _ => false,
    }
}

fn hex_digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn friendly_network_error(prefix: &str, error: ureq::Error) -> String {
    let raw = error.to_string();
    if raw.contains("502") || raw.contains("503") || raw.contains("504") {
        format!("{prefix}: update server is temporarily unavailable. Please try again later.")
    } else {
        format!(
            "{prefix}: network connection failed. Check your internet connection and try again."
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_numeric_version_components() {
        assert!(is_newer_version("0.1.10", "0.1.8"));
        assert!(!is_newer_version("0.1.8", "0.1.10"));
        assert!(!is_newer_version("0.1.8", "0.1.8"));
    }

    #[test]
    fn rejects_non_release_versions() {
        assert!(version_tuple("0.1.8").is_some());
        assert!(version_tuple("0.1").is_none());
        assert!(version_tuple("0.1.8-beta").is_none());
    }
}
