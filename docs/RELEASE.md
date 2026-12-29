# Release procedure

1. Update the version in `Cargo.toml` and `version.json`.
2. Run `cargo fmt --all`, `cargo test`, and `cargo check`.
3. Build the Windows x64 release.
4. Create the portable directory with the executable, README, LICENSE, `version.json`, checksums, and `docs/`.
5. Run `unzip -t` against the final ZIP.
6. Inspect the executable as PE32+ GUI x86-64.
7. Publish a Git tag such as `v0.1.4` to trigger `.github/workflows/windows-release.yml`.
8. Publish the matching Git tag and Release asset; the Windows workflow updates `docs/update-manifest.json` automatically from the generated ZIP checksum.
9. Wait for the GitHub Pages branch deployment to complete.
10. Record the SHA-256 checksum in the release notes.
