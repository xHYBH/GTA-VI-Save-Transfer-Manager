# Release procedure

1. Update the version in `Cargo.toml` and `version.json`.
2. Run `cargo fmt --all`, `cargo test`, and `cargo check`.
3. Build the Windows x64 release.
4. Create the portable directory with the executable, README, LICENSE, `version.json`, checksums, and `docs/`.
5. Run `unzip -t` against the final ZIP.
6. Inspect the executable as PE32+ GUI x86-64.
7. Publish a Git tag such as `v0.1.4` to trigger `.github/workflows/windows-release.yml`.
8. Replace the temporary update URL in `src/update.rs` with the stable GitHub Releases manifest before enabling production updates.
9. Record the SHA-256 checksum in the release notes.
