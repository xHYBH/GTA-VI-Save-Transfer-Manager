<p align="center">
  <!-- Add your uploaded application icon here when ready:
  <img src="assets/application-icon.png" width="100" alt="Application Icon">
  -->
</p>

<h1 align="center">GTA VI Save Transfer Manager</h1>

<p align="center">
  A portable save management utility for Windows.
</p>

> **Experimental branch notice:** This preview is not a published release. The application version remains 0.1.8. The CI preview binary is built with the experimental-preview feature, which disables automatic updates; use the same feature when building this preview locally.

<p align="center">
  <a href="https://github.com/xHYBH/GTA-VI-Save-Transfer-Manager/releases/latest">
    <img src="https://img.shields.io/badge/Platform-Windows%2010%2F11-blue" alt="Platform: Windows 10/11">
  </a>
  <a href="https://www.rust-lang.org/">
    <img src="https://img.shields.io/badge/Built%20with-Rust-orange" alt="Built with Rust">
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-MIT-green" alt="License: MIT">
  </a>
  <a href="https://github.com/xHYBH/GTA-VI-Save-Transfer-Manager/releases/latest">
    <img src="https://img.shields.io/github/v/release/xHYBH/GTA-VI-Save-Transfer-Manager?display_name=tag" alt="Latest release">
  </a>
</p>

**GTA VI Save Transfer Manager** is an unofficial, portable Windows utility for inspecting and transferring GTA VI story-save data between compatible PC runners.

Built with **Rust** and **egui**, the application is designed around three safety principles: preserve the source, back up the destination before writing, and let the user choose exactly which detected saves to transfer.

<p align="center">
  <img width="1198" height="672" alt="GTA VI Save Transfer Manager" src="https://github.com/user-attachments/assets/efef41ec-8bb3-4962-8a17-20d5895e3e5b" />
</p>

> **Important:** A structurally recognized save is not a guarantee that every runner or game build will load it successfully. In-game compatibility must be tested with the specific runner and version.

## Download

**[Download the latest Windows x64 release](https://github.com/xHYBH/GTA-VI-Save-Transfer-Manager/releases/latest)**

### Quick start

1. Download the latest `GTA-VI-Save-Transfer-Windows-x64.zip` from [GitHub Releases](https://github.com/xHYBH/GTA-VI-Save-Transfer-Manager/releases/latest).
2. Extract the ZIP to a normal folder. Do not run the application from inside the ZIP.
3. Launch `GTA-VI-Save-Transfer.exe`.
4. Close the game and both runners before scanning or transferring saves.
5. Select the source and destination, scan, review the detected saves, and transfer only the rows you choose.

The portable Windows build does not require a separate Rust or Python installation. Windows system libraries are provided by Windows itself.

## Current release

| Item | Current information |
|---|---|
| Application version | `0.1.8` |
| Supported release platform | Windows 10/11, 64-bit |
| Package | Portable ZIP |
| Interface language | English |
| UI framework | egui |
| Network access | Optional update check only |
| Telemetry / analytics | None |

Linux is not listed as a supported release platform. An experimental workflow or branch is not a published, supported release.

## Features

- Separate **READ FROM** and **WRITE TO** source/destination selection.
- Detection of known save-location candidates for selected Windows runners.
- Bounded discovery across mounted Windows drive letters (`A:`–`Z:`) for portable installations.
- Manual folder selection for custom or renamed installations.
- Structural checks for the expected `7952987A\\saves\\...` container and basic ASAV fields.
- A save list showing available metadata such as slot, type, title, story progress, version, size, modified time, and parser status.
- Distinction between manual/personal saves and the `SARC0015` autosave.
- User-controlled selection of individual, multiple, all, or no saves.
- Destination backup creation with a SHA-256 manifest before transfer.
- CycloneDX SBOM included in platform release archives.
- A Restore Backup workflow that verifies backup file hashes and runner identity, then creates a safety backup before overwriting matching files.
- Staged destination writes with best-effort rollback if a commit fails; the source is not written by the transfer workflow.
- Background scanning, transfer, restore, and update checks so the GUI remains responsive.
- Bounded all-drive discovery and explicit manual selection when multiple candidate folders are found.
- Optional update checking through the project's GitHub Pages manifest.

## Basic workflow

1. **Close the game and runners.** Do not transfer while either endpoint is actively using the save data.
2. In **READ FROM**, select the runner that currently contains the saves.
3. In **WRITE TO**, select the intended destination runner.
4. Use **Detect Path** or **Detect Both Paths**. Use **Choose...** if the folder is custom. Drive discovery is bounded; if multiple candidates are found, choose the intended folder manually.
5. Select **Scan Saves** and inspect the results.
6. Review the save rows and select only the saves you intend to copy.
7. Select **Transfer Selected**.
8. Review the completion status and confirm that the destination backup exists before launching the destination runner. Use **Restore Backup…** to select a verified backup; the current destination is backed up before restore.

The source folder is intended to remain unchanged. The destination must be an existing, confirmed save folder.

## Supported runners: candidates, not compatibility guarantees

The application includes known path candidates for VODKA, TEQUILA, Victory, Mandy, Vodka Continued, LarpCity, MiniXS, larp-amd, victory-bogdy, JustCity, VIctory-xmem, Darner, ReVIctory, ReVictory-RDNA3, kestrel-next, victory-rx580, Leila, ReVive, vodka-rdna, DarlingLucia, Gimmzy, Kelvaroq, yotikz, clancy-larp, larp-more-better, Palmline, Suspect, coroq, vcrr, and CNF-Larp variants.

These names identify **path-discovery candidates** only. A candidate is not proof that a runner is currently maintained, safe, or able to load a transferred save. The application accepts a location only after checking the expected save-folder structure. Manual selection remains available when paths change.

See [Runner paths and discovery](docs/PATHS.md) for the candidate path table and limitations.

## Validation and compatibility

The application's parser checks file/container structure and selected ASAV fields. This is **structural validation**, not a full semantic validation of every game field and not an in-game compatibility test.

- A file can pass structural checks and still fail to load in a particular runner.
- Runner builds and save formats can change independently.
- Compatibility should be confirmed with the exact runner build and a disposable test save.
- Do not treat a parser test result as proof of successful gameplay loading.

See [Testing and verification](docs/TESTING.md).

## Safety and privacy

- Save scanning, parsing, backup, and transfer are local operations.
- The application does not upload saves, user documents, or runner settings.
- The project does not include telemetry or analytics.
- The transfer workflow does not intentionally edit or delete the source save folder.
- Destination data is backed up before transfer; keep an additional independent backup of valuable saves.
- Close the game and runners before working with their save directories.
- The optional updater uses HTTPS to retrieve a release manifest and, when applicable, a release ZIP. It verifies the downloaded ZIP using SHA-256 before proceeding.
- If an update cannot be verified or completed, do not bypass the check or manually replace files with an unverified package.

The default backup location is:

```text
%USERPROFILE%\\Documents\\GTA VI Save Transfer\\Backups
```

Read the full [Security and privacy notes](docs/SECURITY.md). The restore operation overwrites only files listed in the selected backup manifest and does not delete unrelated destination files.

## Screenshots

Application screenshots will be added here by the maintainer. No placeholder or illustrative UI images are used.

<!--
When screenshots are ready, add them here using repository-relative paths, for example:
![Main window](assets/screenshots/main-window.png)
![Save scan results](assets/screenshots/save-scan.png)
![Transfer and backup review](assets/screenshots/transfer-review.png)
-->

## Localization

The shipped interface is currently **English only**. Arabic, right-to-left layout, and additional languages are planned, but are not included in release `0.1.8`.

The localization plan is documented in [Localization](docs/LOCALIZATION.md). Do not assume that adding a translation file alone enables a language until the application has a locale loader, complete message coverage, and layout-direction handling.

## Updates

Use **Check for Updates** in the application. The updater reads the manifest hosted on [GitHub Pages](https://xhybh.github.io/GTA-VI-Save-Transfer-Manager/), compares the version, downloads a release ZIP only when a newer version is available, and checks the ZIP's SHA-256 value before replacement.

SHA-256 is an integrity check; it is **not** a digital signature and does not establish publisher identity by itself.

See [Update behavior](docs/UPDATES.md). The updater is currently Windows-only; Linux packages use their separate release channel.

## Troubleshooting and help

- **No saves found:** confirm that the selected folder is the actual runner data folder and contains the expected title/user/SCID structure. Try **Choose...** rather than assuming a candidate path is correct.
- **Runner not listed:** use manual folder selection. The candidate list is not exhaustive.
- **Save is rejected:** do not rename or edit the save to bypass validation. Check that the source is complete and use an independent backup.
- **Transfer is blocked:** close the game and both runners, verify that the destination is a confirmed save folder, and ensure there is enough free disk space.
- **Transferred save does not load:** parser acceptance is not an in-game compatibility guarantee. Restore the destination backup and report the exact runner build and steps, without uploading private save data.
- **Updater fails:** keep the current executable, check the network connection, and download releases only from the official repository's Releases page.

For more detail, see [FAQ and troubleshooting](docs/FAQ.md).

## Build from source

Requirements: a Rust toolchain compatible with the repository's `Cargo.toml`, plus the Windows target/toolchain needed for a Windows build.

```bash
cargo fmt --all -- --check
cargo test
cargo check
cargo build --release
```

The documented Windows GNU cross-build command is:

```bash
cargo build --release --target x86_64-pc-windows-gnu
```

See [Contributing](CONTRIBUTING.md) and [Release procedure](docs/RELEASE.md).

## Project documentation

- [Runner paths and discovery](docs/PATHS.md)
- [FAQ and troubleshooting](docs/FAQ.md)
- [Security and privacy](docs/SECURITY.md)
- [Testing and verification](docs/TESTING.md)
- [Update behavior](docs/UPDATES.md)
- [Portable package contents](docs/PACKAGE-CONTENTS.md)
- [Localization plan](docs/LOCALIZATION.md)
- [Release procedure](docs/RELEASE.md)
- [Supply-chain notes](docs/SUPPLY-CHAIN.md)
- [Changelog](CHANGELOG.md)

## Disclaimer

GTA VI Save Transfer Manager is an unofficial third-party project. It is not affiliated with, endorsed by, or sponsored by Rockstar Games or Take-Two Interactive. All trademarks and product names belong to their respective owners.

## License

This project is released under the [MIT License](LICENSE).
