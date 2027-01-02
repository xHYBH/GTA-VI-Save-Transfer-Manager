# Release procedure

Use this checklist when preparing a new application release. Keep the version in the application, package metadata, Git tag, release asset, and update manifest synchronized.

## Before building

1. Update the version in `Cargo.toml` and `version.json`.
2. Prepare the GitHub Release notes with the user-visible changes.
3. Review documentation and confirm that platform and compatibility claims match the actual build.
4. Run `cargo fmt --all -- --check`, `cargo test`, and `cargo check`.
5. Build the intended Windows x64 release.
6. Create the portable directory using the current packaging workflow.
7. Generate and inspect the package checksum file.
8. Run an archive integrity check such as `unzip -t`.
9. Inspect the executable as the expected Windows x64 GUI binary.

## Publish

1. Create and push a matching version tag, for example `vX.Y.Z`.
2. Allow `.github/workflows/windows-release.yml` to build and publish the matching release asset.
3. Confirm the GitHub Release contains the expected Windows x64 ZIP.
4. Confirm the workflow updates `docs/update-manifest.json` using the actual release asset URL and generated SHA-256 digest.
5. Wait for the GitHub Pages deployment to complete.
6. Open the manifest URL and verify its version, URL, and digest against the published ZIP.
7. Test the update path from the previous supported version when practical.

## Release integrity

The manifest SHA-256 value must be generated from the exact published ZIP. Do not hand-copy a digest from a different build. SHA-256 is an integrity check, not a digital signature.

## Platform support

Only list platforms for which a release asset is published and the relevant workflow/build has been validated. An experimental branch or successful cross-build alone does not make a platform a supported release.

## Compatibility claims

Do not claim that a runner is in-game tested unless the exact runner build and save transfer have been manually verified. Keep structural parser tests separate from end-to-end game compatibility tests.
