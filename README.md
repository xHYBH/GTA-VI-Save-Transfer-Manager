# GTA VI Save Transfer Manager

**GTA VI Save Transfer Manager** is a portable Windows 10/11 x64 desktop utility for inspecting and transferring validated GTA VI story saves between compatible PC runners.

The application is built with Rust and egui. It is designed around three rules: the source is never modified, every transfer creates a destination backup, and only validated save data selected by the user is transferred.

<p align="center">
  <img width="1198" height="672" alt="GTA VI Save Transfer Manager" src="https://github.com/user-attachments/assets/efef41ec-8bb3-4962-8a17-20d5895e3e5b" />
</p>

## Current release

- Version: `0.1.8`
- Platform: Windows 10/11, 64-bit
- Distribution: portable ZIP
- UI: English, neon Vice City-inspired theme
- Network: only the optional update checker uses HTTP(S); save scanning and transfer are local
- Telemetry and analytics: none

## What the application does

- Selects a source runner and a destination runner in separate **READ FROM** and **WRITE TO** cards.
- Detects known save locations for supported Windows runners.
- Scans all available Windows drive letters (`A:` through `Z:`) with a bounded search for portable installations.
- Allows manual folder selection when an installation uses a custom path.
- Validates the expected `7952987A\\saves\\...` container structure and basic ASAV fields.
- Lists saves by slot, type, title, story progress, version, size, modified date/time, and validity.
- Distinguishes personal/manual saves from the `SARC0015` autosave.
- Lets the user select one, several, all, or no saves before transfer.
- Creates a SHA-256 backup manifest before writing to the destination.
- Writes staged destination versions without editing or deleting the source.
- Provides an optional `Check for Updates` action.

## Supported runners and path policy

The application has known candidates for VODKA, TEQUILA, Victory, Mandy, Vodka Continued, LarpCity, MiniXS, larp-amd, victory-bogdy, JustCity, VIctory-xmem, Darner, ReVIctory, ReVictory-RDNA3, kestrel-next, victory-rx580, Leila, ReVive, vodka-rdna, DarlingLucia, Gimmzy, Kelvaroq, yotikz, clancy-larp, larp-more-better, Palmline, Suspect, coroq, vcrr, and CNF-Larp variants.

Known candidates are only hints. A folder is accepted as a save location only after the application confirms the actual title/user/SCID save structure. See [`docs/PATHS.md`](docs/PATHS.md) for the path table and limitations.

## Basic workflow

1. Close the game and the runners involved in the transfer.
2. In **READ FROM**, choose the runner containing the saves.
3. In **WRITE TO**, choose the destination runner.
4. Use **Detect Path**, **Detect Both Paths**, or **Scan All Drives**. Use **Choose...** for a custom folder.
5. Press **Scan Saves** and review the table.
6. Clear or adjust the row checkboxes as needed.
7. Press **Transfer Selected**.
8. Review the status message and the backup created before the transfer.

The source save folder remains unchanged. The destination must be an existing, confirmed save folder.

## Safety and privacy

The application does not use telemetry, analytics, cloud save synchronization, PowerShell, CMD, or an installer. Save inspection, validation, backup, and transfer are local operations. The optional update checker downloads only a release manifest and a release ZIP when a newer version is available; it does not upload saves or personal files.

Backups are written under:

```text
%USERPROFILE%\\Documents\\GTA VI Save Transfer\\Backups
```

Do not use irreplaceable saves as the only copy. The current project has automated format/parser tests, but it has not been validated by loading a transferred save inside every listed runner.

## Portable package contents

```text
GTA-VI-Save-Transfer-Windows-x64/
├── GTA-VI-Save-Transfer.exe
├── README.md
├── LICENSE
├── CHANGELOG.md
├── CONTRIBUTING.md
├── version.json
├── checksums.txt
├── assets/
│   ├── gta6-save-transfer.ico
│   └── gta6-save-transfer-reference.png
└── docs/
    ├── PATHS.md
    ├── PACKAGE-CONTENTS.md
    ├── RELEASE.md
    ├── SECURITY.md
    ├── TESTING.md
    └── UPDATES.md
```

No Rust, Python, runtime installer, plugin, or external DLL package is required for the portable Windows build. Windows system libraries remain required by the operating system.

## Updates

The application includes **Check for Updates**. A release manifest is compared with the embedded application version, the ZIP is downloaded only when a newer version exists, and its SHA-256 is checked before installation. The updater starts separately, the original process exits, the EXE is replaced while unlocked, the previous EXE is retained as `GTA-VI-Save-Transfer.exe.previous`, and one new process is started.

The project website and permanent update manifest are hosted on GitHub Pages at [xhybh.github.io/GTA-VI-Save-Transfer-Manager](https://xhybh.github.io/GTA-VI-Save-Transfer-Manager/). The updater reads `update-manifest.json` from that site and downloads the verified ZIP from GitHub Releases. Each tagged release updates the manifest version, asset URL, and SHA-256 value automatically.

## Build from source

```text
cargo fmt --all
cargo test
cargo check
cargo build --release
```

For the tested cross-build used by this workspace:

```text
cargo build --release --target x86_64-pc-windows-gnu
```

## References and license

The ASAV/container research follows the public project [`Noamb15/gta6-save-to-anything`](https://github.com/Noamb15/gta6-save-to-anything) and its public inspection code. The project also references the public VODKA and TEQUILA repositories for runner path conventions. This application keeps its own UI, backup, path policy, and transfer workflow.

This project is released under the MIT License. See [`LICENSE`](LICENSE).
