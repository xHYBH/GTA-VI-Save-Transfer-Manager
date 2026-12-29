# Updates

**Experimental preview builds:** the CI preview binary is compiled with the experimental-preview Cargo feature, which disables the production update manifest. To build the preview locally, use `cargo build --release --features experimental-preview`. Builds using the default feature set retain the stable updater behavior. Obtain experimental code only from the draft pull request branch.

The optional Check for Updates action currently applies to the Windows x64 build only. Linux users should obtain updates from the separate Linux GitHub Release.

The Windows updater reads the permanent GitHub Pages manifest:

https://xhybh.github.io/GTA-VI-Save-Transfer-Manager/update-manifest.json

## Experimental update flow

1. Request the JSON manifest over HTTPS.
2. Validate a numeric major.minor.patch version.
3. Require the exact expected Windows release asset URL for this repository and version.
4. Download the ZIP with a 512 MiB maximum size.
5. Calculate the downloaded ZIP's SHA-256 digest and compare it with the manifest.
6. Start the updater helper and exit the original application.
7. Inspect ZIP entry paths and extract only GTA-VI-Save-Transfer.exe.
8. Wait for the original executable to become available.
9. Retain the previous executable under a versioned .previous name.
10. Replace and restart the application; attempt rollback if replacement or restart fails.

The updater does not read, move, or modify source or destination save folders.

## Integrity and trust

SHA-256 verifies that the downloaded bytes match the digest published in the manifest. It detects corruption or unexpected changes relative to that manifest. It is not a digital signature, does not provide a signing identity, and does not independently authenticate the publisher.

## Release channel boundaries

- The permanent manifest is for Windows x64 only.
- Linux builds use a separate release asset and are not updated by the Windows updater.
- Experimental branches and draft pull requests do not update the permanent manifest.
- The manifest must only be changed by the Windows release workflow after a matching versioned release asset is published.

If an update cannot be verified or completed, keep the current executable and obtain releases only from the repository's official Releases page.
