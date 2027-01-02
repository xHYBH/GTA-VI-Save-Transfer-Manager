<img width="1728" height="576" alt="GTA VI Save Transfer" src="https://github.com/user-attachments/assets/a3000813-ed99-4658-804e-dac82dd6c63f" />

<h1 align="center">GTA VI Save Transfer Manager</h1>

<p align="center">
  Portable Windows tool for inspecting and transferring GTA VI story saves between supported PC runners.
</p>

<p align="center">
  <a href="https://github.com/xHYBH/GTA-VI-Save-Transfer-Manager/releases/latest"><img src="https://img.shields.io/github/v/release/xHYBH/GTA-VI-Save-Transfer-Manager?display_name=tag" alt="Latest release"></a>
  <a href="https://github.com/xHYBH/GTA-VI-Save-Transfer-Manager/releases/latest"><img src="https://img.shields.io/badge/platform-Windows%20x64-2563eb" alt="Windows x64"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-22c55e" alt="MIT License"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/built%20with-Rust-orange" alt="Built with Rust"></a>
</p>

> Unofficial third-party software. It is not affiliated with, endorsed by, or sponsored by Rockstar Games or Take-Two Interactive.

## What the application does

GTA VI Save Transfer Manager helps you find, inspect, select, back up, and transfer story-save data between supported Windows PC runners.

The application is designed around three rules:

- The source save folder is not edited or deleted.
- The destination is backed up before a transfer.
- The user selects exactly which saves to copy.

The application performs local save scanning and transfer. It does not upload save files or use telemetry.

## Current release

| Item | Value |
|---|---|
| Version | `0.1.10` |
| Platform | Windows x64 |
| Distribution | Portable ZIP |
| Interface | English only |
| Framework | Rust + egui |
| Update channel | Official GitHub Pages manifest |
| License | MIT |

Windows is the only published release platform. No Linux package is included in the current release.

## Download and start

1. Open the [latest GitHub Release](https://github.com/xHYBH/GTA-VI-Save-Transfer-Manager/releases/latest).
2. Download `GTA-VI-Save-Transfer-Windows-x64.zip`.
3. Extract the ZIP to a normal folder.
4. Run `GTA-VI-Save-Transfer.exe`.

Do not run the executable from inside the ZIP file. The portable package does not require Rust, Python, or a separate application runtime.

## Transfer a save

1. Close the game and both runners before scanning or transferring.
2. In **READ FROM**, select the runner that contains the source saves.
3. In **WRITE TO**, select the destination runner.
4. Use **Scan all drives** to search mounted Windows drives, or use **Detect path** and **Choose folder** for a specific location.
5. Select **Scan saves**.
6. Review the save library. Each row can show the save name, type, title, story progress, version, size, modified time, and validation status.
7. Select one or more saves. Use **Select all** or **Clear selection** when needed.
8. Select **Transfer selected**.
9. Review **TRANSFER STATUS** before opening the destination runner.

Use **Swap source / destination** when the transfer direction needs to be reversed.

## Save inspection and safety

The save library distinguishes between **Manual** saves and **Autosave** entries. It displays story progress when that information is available in the save data.

Before writing to the destination, the application creates a backup under:

```text
%USERPROFILE%\Documents\GTA VI Save Transfer\Backups
```

The transfer copies the complete save-version directory, including the files required by the save format. It verifies the copied data before completing the operation.

Structural validation checks whether the expected save container and selected ASAV fields are present. A structurally valid save may still depend on the exact runner build and game environment for in-game loading.

## Path discovery

The application checks known path candidates and accepts a candidate only when the expected save-folder structure is present. Manual folder selection remains available for custom, renamed, portable, or newly released runners.

Supported path candidates include the following runner families:

- VODKA and VODKA variants.
- TEQUILA and Quila Launcher.
- Victory variants, Mandy, ReVive, ReVIctory, and ReVictory-RDNA3.
- LarpCity, MiniXS, larp-amd, Gimmzy, Kelvaroq, and related runners.
- Darner, JustCity, Leila, DarlingLucia, Suspect, Coroq, and CNF-Larp variants.
- WingVIn.
- SHADDER.
- KytyPS5.

See [Runner paths and discovery](docs/PATHS.md) for the current path candidates and their limitations.

## Updates

Select **Check for updates** in the application to query the official update manifest:

```text
https://xhybh.github.io/GTA-VI-Save-Transfer-Manager/update-manifest.json
```

When a newer release is available, the application downloads the official Windows ZIP, verifies its SHA-256 value, replaces the executable through a staged updater, and restarts the application.

The update status shows the current version and the result of the last check. SHA-256 verifies the downloaded bytes against the published manifest; it is not a digital signature.

See [Update behavior](docs/UPDATES.md).

## Troubleshooting

**No saves were found**

Confirm that the selected folder is the actual save folder and contains the expected title, user, and SCID structure. Try **Choose folder** if automatic detection does not find the location.

**A runner path is missing**

Use manual folder selection. Runner installations and portable layouts can change, and the candidate list cannot cover every custom installation.

**Transfer is blocked**

Close the game and both runners. Confirm that the destination is an existing save folder and that enough disk space is available for the backup and transfer.

**The transferred save does not load**

Restore the destination backup and test with a disposable save. Include the exact runner build and reproduction steps when reporting the issue. Do not upload private save files.

**An update fails**

Keep the current executable, check the network connection, and download releases only from the official repository.

See [FAQ and troubleshooting](docs/FAQ.md) and [Security and privacy](docs/SECURITY.md).

## Build from source

A Rust toolchain and the required Windows target are needed to build the application.

```bash
cargo fmt --all -- --check
cargo test
cargo check
cargo build --release
```

For the Windows GNU target used for local cross-compilation:

```bash
cargo build --release --locked --target x86_64-pc-windows-gnu
```

The Windows release workflow builds the portable package, generates SHA-256 checksums, publishes the GitHub Release assets, and updates the permanent update manifest.

## Project documentation

- [Runner paths and discovery](docs/PATHS.md)
- [FAQ and troubleshooting](docs/FAQ.md)
- [Security and privacy](docs/SECURITY.md)
- [Testing and verification](docs/TESTING.md)
- [Update behavior](docs/UPDATES.md)
- [Portable package contents](docs/PACKAGE-CONTENTS.md)
- [Release procedure](docs/RELEASE.md)
- [Contributing](CONTRIBUTING.md)

## License

This project is released under the [MIT License](LICENSE).
