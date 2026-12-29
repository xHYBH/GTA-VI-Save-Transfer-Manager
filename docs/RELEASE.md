# Release procedure

Use this checklist only when the maintainer explicitly approves a release. Experimental branches and draft pull requests must not publish assets, tags, or update-manifest changes.

## Before building

1. Confirm the proposed version in Cargo.toml and version.json.
2. Update CHANGELOG.md with user-visible changes.
3. Review documentation and ensure platform and compatibility claims match the actual build.
4. Require the CI workflow to pass on Ubuntu and Windows.
5. Run formatting, locked tests, and locked compilation checks.
6. Build the intended platform target and inspect the resulting binary.
7. Create the portable package and inspect its exact contents.
8. Generate and inspect the package checksum file.
9. Generate the CycloneDX SBOM and confirm it is included in the package.
10. Run an archive integrity check.
11. Complete the manual save/restore/update test matrix in Testing and verification.

## Publish

1. Obtain explicit maintainer approval before creating a release tag.
2. Create and push a matching version tag, for example vX.Y.Z.
3. Allow the relevant release workflow to build and publish the matching release asset.
4. Confirm the GitHub Release contains the expected platform asset and the separate sbom.cdx.json asset.
5. For Windows, confirm the workflow updates docs/update-manifest.json using the actual release asset URL and generated SHA-256 digest.
6. Wait for GitHub Pages deployment to complete.
7. Open the manifest URL and verify its version, URL, and digest against the published ZIP.
8. Test the update path from the previous supported version when practical.

## Release integrity

The manifest SHA-256 value must be generated from the exact published ZIP. Do not hand-copy a digest from a different build. SHA-256 is an integrity check, not a digital signature.

Code signing is not configured because no signing identity/certificate is available in the repository. Do not claim that executables are signed unless signing is implemented and verified. See Supply-chain notes.

## Platform support

Only list platforms for which a release asset is published and the relevant workflow/build has been validated. A successful cross-build or experimental pre-release alone does not establish full platform support.

## Compatibility claims

Do not claim that a runner is in-game tested unless the exact runner build and save transfer have been manually verified. Keep structural parser tests separate from end-to-end game compatibility tests.
