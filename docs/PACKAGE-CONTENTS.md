# Portable package contents

The ZIP is self-contained for normal Windows use. Extract the directory and start `GTA-VI-Save-Transfer.exe`; do not run the executable from inside the ZIP.

| Path | Purpose |
|---|---|
| `GTA-VI-Save-Transfer.exe` | Windows x64 GUI application and transfer engine. |
| `README.md` | Installation-free usage, safety rules, supported runners, and build notes. |
| `LICENSE` | MIT License terms. |
| `CHANGELOG.md` | Changes recorded for releases 0.1.1 through 0.1.4. |
| `CONTRIBUTING.md` | Development and safety rules for future changes. |
| `version.json` | Package name, version, platform, update mode, and source-safety metadata. |
| `checksums.txt` | SHA-256 hashes of every packaged file except the checksum file itself. |
| `docs/PATHS.md` | Known runner candidates and path-discovery policy. |
| `docs/index.html` | Permanent GitHub Pages project website source. |
| `docs/update-manifest.json` | Public updater manifest served by GitHub Pages. |
| `docs/RELEASE.md` | Release and publication procedure. |
| `docs/SECURITY.md` | Local-data boundaries, update networking, and security checklist. |
| `docs/TESTING.md` | Completed automated checks and Windows validation still required. |
| `docs/UPDATES.md` | Self-updater behavior and temporary test-channel limitations. |

The package does not include Rust, Python, an installer, a console launcher, telemetry, or cloud-save components. Windows system libraries are provided by Windows itself.
