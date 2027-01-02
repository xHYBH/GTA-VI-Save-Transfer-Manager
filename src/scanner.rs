use crate::{
    asav::{self, SaveInfo},
    error::{AppError, Result},
    hash::slot_folder,
};
use chrono::{DateTime, Local};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

pub const TITLE_ID: &str = "7952987A";
pub const USER: &str = "0009000000000001";
pub const SCID: &str = "00000000-0000-0000-0000-00007952987a";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Emulator {
    Vodka,
    Tequila,
    Victory,
    Mandy,
    VodkaContinued,
    LarpCity,
    MiniXs,
    LarpAmd,
    VictoryBogdy,
    JustCity,
    VictoryXmem,
    Darner,
    ReVictory,
    ReVictoryRdna3,
    KestrelNext,
    VictoryRx580,
    Leila,
    ReVive,
    VodkaRdna,
    DarlingLucia,
    Gimmzy,
    Kelvaroq,
    Yotikz,
    Clancy,
    LarpMoreBetter,
    Palmline,
    Suspect,
    Coroq,
    Vcrr,
    CnfLarpCommunity,
    CnfLarpAmd,
    CnfLarp,
    WingVIn,
    Shadder,
    KytyPs5,
}
impl Emulator {
    pub fn name(self) -> &'static str {
        match self {
            Self::Vodka => "VODKA",
            Self::Tequila => "TEQUILA",
            Self::Victory => "Victory",
            Self::Mandy => "Mandy",
            Self::VodkaContinued => "Vodka Continued",
            Self::LarpCity => "LarpCity",
            Self::MiniXs => "MiniXS",
            Self::LarpAmd => "larp-amd",
            Self::VictoryBogdy => "victory-bogdy",
            Self::JustCity => "JustCity",
            Self::VictoryXmem => "VIctory-xmem",
            Self::Darner => "Darner",
            Self::ReVictory => "ReVIctory",
            Self::ReVictoryRdna3 => "ReVictory-RDNA3",
            Self::KestrelNext => "kestrel-next",
            Self::VictoryRx580 => "victory-rx580",
            Self::Leila => "Leila",
            Self::ReVive => "ReVive",
            Self::VodkaRdna => "vodka-rdna",
            Self::DarlingLucia => "DarlingLucia",
            Self::Gimmzy => "Gimmzy",
            Self::Kelvaroq => "Kelvaroq",
            Self::Yotikz => "yotikz",
            Self::Clancy => "clancy-larp",
            Self::LarpMoreBetter => "larp-more-better",
            Self::Palmline => "Palmline",
            Self::Suspect => "Suspect",
            Self::Coroq => "coroq",
            Self::Vcrr => "vcrr",
            Self::CnfLarpCommunity => "CNF-Larp-Community",
            Self::CnfLarpAmd => "CNF-Larp-AMD",
            Self::CnfLarp => "CNF-Larp",
            Self::WingVIn => "WingVIn",
            Self::Shadder => "SHADDER",
            Self::KytyPs5 => "KytyPS5",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveKind {
    Manual,
    Autosave,
}
impl SaveKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Manual => "Manual",
            Self::Autosave => "Autosave",
        }
    }
}
#[derive(Clone, Debug)]
pub struct SaveEntry {
    pub name: String,
    pub version: String,
    pub folder: PathBuf,
    pub data: Vec<u8>,
    pub info: SaveInfo,
    pub valid: bool,
    pub selected: bool,
    pub modified: String,
    pub modified_unix: u64,
    pub kind: SaveKind,
}

pub fn candidates(e: Emulator) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut add = |p: PathBuf| {
        if !out.contains(&p) {
            out.push(p);
        }
    };
    if let Some(p) = env::var_os("GTA6_SAVE_DATA_DIR").map(PathBuf::from) {
        add(p);
    }
    match e {
        Emulator::Vodka => {
            if let Some(p) = env::var_os("LARP_DATA_DIR") {
                add(PathBuf::from(p));
            }
            if let Some(appdata) = env::var_os("APPDATA") {
                let base = PathBuf::from(appdata).join("app.skuza.vodka");
                if let Ok(text) = fs::read_to_string(base.join("launcher-config.json")) {
                    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) {
                        if let Some(path) = json.pointer("/paths/dataDir").and_then(|v| v.as_str())
                        {
                            add(PathBuf::from(path));
                        }
                    }
                }
                add(base.join("data"));
            }
            if let Some(p) = env::var_os("LOCALAPPDATA") {
                add(PathBuf::from(p).join("larp/data"));
            }
            for parent in portable_parents() {
                add(parent.join("vodka/data"));
                add(parent.join("VODKA/data"));
            }
            for root in local_appdata_roots() {
                add(root.join("app.skuza.vodka/data"));
                add(root.join("larp/data"));
            }
        }
        Emulator::Tequila => {
            if let Some(p) = env::var_os("TEQUILA_DATA_DIR") {
                add(PathBuf::from(p));
            }
            if let Some(p) = env::var_os("QUILA_DATA_DIR") {
                add(PathBuf::from(p));
            }
            for parent in portable_parents() {
                add(parent.join("TEQUILA/runner/data"));
                add(parent.join("tequila/runner/data"));
                add(parent.join("Quila/runner/data"));
                add(parent.join("quila/runner/data"));
            }
            add(PathBuf::from(r"C:\Games\TEQUILA\runner\data"));
            add(PathBuf::from(r"D:\Games\TEQUILA\runner\data"));
            add(PathBuf::from(r"C:\Games\QUILA\runner\data"));
            add(PathBuf::from(r"D:\Games\QUILA\runner\data"));
            if let Some(p) = env::var_os("LOCALAPPDATA") {
                let root = PathBuf::from(p);
                add(root.join("tequila/data"));
                add(root.join("app.tequila.launcher/data"));
                add(root.join("app.quila.launcher/data"));
                add(root.join("quila-launcher/data"));
            }
            for root in local_appdata_roots() {
                add(root.join("tequila/data"));
                add(root.join("TEQUILA/data"));
                add(root.join("TEQUILA/runner/data"));
                add(root.join("app.tequila.launcher/data"));
                add(root.join("app.quila.launcher/data"));
                add(root.join("quila-launcher/data"));
            }
        }
        Emulator::WingVIn => {
            for parent in portable_parents() {
                add(parent.join("WingVIn/saves"));
                add(parent.join("wingvin/saves"));
                add(parent.join("saves"));
            }
        }
        Emulator::Shadder => {
            for parent in portable_parents() {
                add(parent.join("SHADDER/data"));
                add(parent.join("shadder/data"));
                add(parent.join("data"));
            }
        }
        Emulator::KytyPs5 => {
            for parent in portable_parents() {
                add(parent.join("KytyPS5/_SaveData"));
                add(parent.join("kyty/_SaveData"));
                add(parent.join("_SaveData"));
            }
        }
        other => {
            for path in known_local_appdata_paths(other) {
                add(path);
            }
            for parent in portable_parents() {
                add(parent.join("data"));
                add(parent.join("native/data"));
                add(parent.join("runner/data"));
            }
        }
    }
    out
}

fn known_local_appdata_paths(e: Emulator) -> Vec<PathBuf> {
    let roots = local_appdata_roots();
    if roots.is_empty() {
        return Vec::new();
    }
    let names: &[&str] = match e {
        Emulator::Victory | Emulator::VictoryXmem | Emulator::VictoryRx580 => &["victory/data"],
        Emulator::Mandy => &["Leonida/d3d12/data"],
        Emulator::LarpCity | Emulator::MiniXs | Emulator::LarpAmd | Emulator::Gimmzy => {
            &["larp/data"]
        }
        Emulator::VictoryBogdy => &["VIctoryBogdy/data", "victory/data"],
        Emulator::JustCity => &["JustCity/data"],
        Emulator::Darner => &["darner/data"],
        Emulator::ReVictory => &["revictory/data"],
        Emulator::ReVictoryRdna3 => &["larp/data"],
        Emulator::KestrelNext => &["kestrel-next/data"],
        Emulator::Leila => &["Leila/data"],
        Emulator::ReVive => &["VictoryX/game/data"],
        Emulator::DarlingLucia => &["DarlingLucia/data"],
        Emulator::Kelvaroq => &["Kelvaroq/data"],
        Emulator::Suspect => &[
            "Suspect/data",
            "Suspect/native/home/data",
            "VIctorySuspect/data",
        ],
        Emulator::Coroq => &["Coroq/data"],
        Emulator::CnfLarpCommunity => &["CNF-Larp-Community/data"],
        Emulator::CnfLarpAmd => &["CNF-Larp-AMD/data"],
        Emulator::CnfLarp => &["CNF-Larp/data"],
        Emulator::Palmline => &["palmline/data"],
        Emulator::VodkaRdna => &["app.vglalala.vodka-rdna/data"],
        Emulator::VodkaContinued
        | Emulator::Yotikz
        | Emulator::Clancy
        | Emulator::LarpMoreBetter
        | Emulator::Vcrr
        | Emulator::Tequila
        | Emulator::Vodka
        | Emulator::WingVIn
        | Emulator::Shadder
        | Emulator::KytyPs5 => &[],
    };
    roots
        .into_iter()
        .flat_map(|root| names.iter().map(move |path| root.join(path)))
        .collect()
}

fn local_appdata_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(path) = env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        roots.push(path);
    }
    if let Some(path) = env::var_os("APPDATA").map(PathBuf::from) {
        roots.push(path);
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(home) = env::var_os("HOME").map(PathBuf::from) {
            roots.push(
                env::var_os("XDG_DATA_HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| home.join(".local/share")),
            );
            roots.push(
                env::var_os("XDG_CONFIG_HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| home.join(".config")),
            );
            let wine_prefixes = env::var_os("WINEPREFIX")
                .map(PathBuf::from)
                .into_iter()
                .chain(std::iter::once(home.join(".wine")));
            for prefix in wine_prefixes {
                if let Some(user) = env::var_os("USER") {
                    let user = user.to_string_lossy();
                    roots.push(
                        prefix
                            .join("drive_c/users")
                            .join(user.as_ref())
                            .join("AppData/Local"),
                    );
                    roots.push(
                        prefix
                            .join("drive_c/users")
                            .join(user.as_ref())
                            .join("AppData/Roaming"),
                    );
                }
            }
        }
    }
    roots.sort();
    roots.dedup();
    roots
}

fn portable_parents() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(home) = env::var_os("USERPROFILE").map(PathBuf::from) {
        for name in ["Desktop", "Downloads", "Documents"] {
            out.push(home.join(name));
        }
    }
    #[cfg(not(target_os = "windows"))]
    if let Some(home) = env::var_os("HOME").map(PathBuf::from) {
        for name in [
            "Desktop",
            "Downloads",
            "Documents",
            ".local/share",
            ".config",
        ] {
            out.push(home.join(name));
        }
        for root in ["/mnt", "/media", "/run/media"] {
            out.push(PathBuf::from(root));
        }
    }
    #[cfg(target_os = "windows")]
    for path in [
        r"C:\Games",
        r"D:\Games",
        r"E:\Games",
        r"C:\",
        r"D:\",
        r"E:\",
    ] {
        out.push(PathBuf::from(path));
    }
    out
}
fn save_root(data: &Path) -> Option<PathBuf> {
    let p = data.join(TITLE_ID).join("saves").join(USER).join(SCID);
    if p.is_dir() { Some(p) } else { None }
}
pub fn detect(e: Emulator) -> Vec<PathBuf> {
    candidates(e)
        .into_iter()
        .filter_map(|p| save_root(&p))
        .collect()
}

/// Detect confirmed save roots on every mounted Windows drive. The walk is
/// intentionally bounded and skips system-heavy folders; it never reads or
/// modifies save files during discovery.
pub fn detect_all_drives(e: Emulator) -> Vec<PathBuf> {
    let mut data_dirs = candidates(e);
    let mut seen = data_dirs
        .iter()
        .cloned()
        .collect::<std::collections::HashSet<_>>();
    for drive in drive_roots() {
        collect_data_dirs(&drive, 0, &mut data_dirs, &mut seen);
    }
    data_dirs
        .into_iter()
        .filter_map(|p| save_root(&p))
        .collect()
}

fn drive_roots() -> Vec<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        (b'A'..=b'Z')
            .map(|letter| PathBuf::from(format!("{}:\\", letter as char)))
            .filter(|path| path.is_dir())
            .collect()
    }
    #[cfg(not(target_os = "windows"))]
    {
        ["/mnt", "/media", "/run/media"]
            .into_iter()
            .map(PathBuf::from)
            .filter(|path| path.is_dir())
            .collect()
    }
}

fn collect_data_dirs(
    directory: &Path,
    depth: u8,
    output: &mut Vec<PathBuf>,
    seen: &mut std::collections::HashSet<PathBuf>,
) {
    if depth > 4 {
        return;
    }
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if matches!(
            name.as_str(),
            "windows" | "$recycle.bin" | "system volume information" | "node_modules" | ".git"
        ) {
            continue;
        }
        if matches!(name.as_str(), "data" | "saves" | "_savedata") && seen.insert(path.clone()) {
            output.push(path.clone());
        }
        if matches!(
            name.as_str(),
            "vodka" | "tequila" | "runner" | "games" | "emulators"
        ) {
            collect_data_dirs(&path, depth + 1, output, seen);
        } else if depth < 4 {
            collect_data_dirs(&path, depth + 1, output, seen);
        }
    }
}
pub fn scan(root: &Path) -> Result<Vec<SaveEntry>> {
    if !root.is_dir() {
        return Err(AppError::User(format!(
            "Save folder not found: {}",
            root.display()
        )));
    }
    let mut out = Vec::new();
    for s in fs::read_dir(root)? {
        let s = s?;
        if !s.file_type()?.is_dir() {
            continue;
        }
        let n = s.file_name().to_string_lossy().to_string();
        let Some((name, hash)) = n.rsplit_once('~') else {
            continue;
        };
        if slot_folder(name) != n && !hash.is_empty() {
            continue;
        }
        let mut vers: Vec<(u64, PathBuf)> = fs::read_dir(s.path())?
            .filter_map(|e| e.ok())
            .filter_map(|e| {
                let n = e.file_name().to_string_lossy().to_string();
                Some((n.strip_prefix('v')?.parse().ok()?, e.path()))
            })
            .collect();
        vers.sort_by_key(|x| std::cmp::Reverse(x.0));
        for (vn, vp) in vers {
            let p0 = vp.join("0");
            if let Ok(data) = fs::read(&p0) {
                match asav::validate_basic(&data) {
                    Ok(info) => {
                        let metadata = fs::metadata(&p0)?;
                        let modified_time = metadata.modified().unwrap_or(std::time::UNIX_EPOCH);
                        let modified_unix = modified_time
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_secs())
                            .unwrap_or(0);
                        let modified = DateTime::<Local>::from(modified_time)
                            .format("%Y-%m-%d %H:%M:%S")
                            .to_string();
                        out.push(SaveEntry {
                            name: name.into(),
                            version: format!("v{vn}"),
                            folder: vp,
                            data,
                            info,
                            valid: true,
                            selected: true,
                            modified,
                            modified_unix,
                            kind: if name.eq_ignore_ascii_case("SARC0015") {
                                SaveKind::Autosave
                            } else {
                                SaveKind::Manual
                            },
                        });
                        break;
                    }
                    Err(_) => {}
                }
            }
        }
    }
    out.sort_by_key(|e| std::cmp::Reverse(e.modified_unix));
    Ok(out)
}
