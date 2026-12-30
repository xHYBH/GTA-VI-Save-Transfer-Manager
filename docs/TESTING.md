# Testing and verification

## Automated checks completed

The current source test suite contains six passing tests covering:

- Rejection of truncated ASAV input.
- Rejection of an incorrect magic value.
- Story progress extraction from ASAV list bits.
- FNV-1a empty-input basis behavior.
- Lowercase hashed slot-folder naming.
- Complete save-version copying, including nested files, without rebuilding save files.

The release process also verifies Rust formatting, `cargo check`, Windows cross-compilation, PE GUI type, ZIP integrity, and the generated SHA-256 checksum file.

## Manual Windows checks still required

These require a real Windows machine and representative runner builds:

- Start the GUI without a console window.
- Detect VODKA and TEQUILA paths.
- Detect known runners and custom paths.
- Scan all mounted drives without a hang or excessive disk activity.
- VODKA to TEQUILA and TEQUILA to VODKA transfers.
- Multiple manual saves and autosave selection.
- Source byte equality before and after transfer.
- Backup creation and restore procedure.
- Existing destination slot/version handling.
- Interrupted staging and low disk space.
- Update download, checksum rejection, original-process exit, replacement, rollback copy, and single restart.
- Load transferred saves in each supported runner.

No in-game load result is claimed until it is performed on the actual runner. Do not use irreplaceable saves as the only backup during testing.
