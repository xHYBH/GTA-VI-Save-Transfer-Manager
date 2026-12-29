# Testing and verification

## Automated CI

The experimental safety-hardening branch adds a CI workflow that runs on pull requests, pushes to main, and manual dispatch on both Ubuntu and Windows. It checks formatting, unit tests, compilation, and release-mode builds using the locked dependency graph, then generates a CycloneDX JSON SBOM and uploads it as a workflow artifact.

A green build does not prove that a save loads in a game or runner.

## Unit tests in the experimental branch

The branch adds tests for:

- ASAV truncated-input and wrong-magic rejection.
- ASAV progress extraction.
- FNV-1a basis behavior and slot-folder naming.
- Unsafe slot-name rejection and source/destination path overlap.
- Unique transfer staging paths.
- Backup manifest path traversal rejection.
- Numeric version ordering and invalid updater versions.

The test suite is expected to contain eleven unit tests after these changes. This count is not a statement that the tests have passed; use the CI result attached to the draft pull request for the actual outcome.

## Manual Windows checks still required

These require a real Windows machine and representative runner builds:

- Start the GUI without a console window.
- Detect VODKA and TEQUILA paths, including multiple-match behavior.
- Confirm drive discovery stops at its configured time and directory limits.
- Scan while the GUI remains responsive.
- VODKA to TEQUILA and TEQUILA to VODKA transfers.
- Multiple manual saves and autosave selection.
- Source byte equality before and after transfer.
- Rejection of identical, nested, malformed, and mismatched source/destination roots.
- Destination backup creation, manifest verification, and restore.
- Reject restoring a backup created for the other runner type.
- Restore rollback after simulated write/rename failure.
- Existing destination slot/version handling.
- Interrupted staging and low disk space.
- Update URL rejection, checksum rejection, oversized package rejection, safe ZIP extraction, executable replacement, rollback, and restart.
- Load transferred saves in each exact runner build being described as compatible.

No in-game load result is claimed until it is performed on the actual runner. Do not use irreplaceable saves as the only backup during testing.
