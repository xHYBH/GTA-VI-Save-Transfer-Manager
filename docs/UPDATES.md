# Updates

The application includes an optional **Check for Updates** action. The current update channel is the permanent GitHub Pages manifest:

`https://xhybh.github.io/GTA-VI-Save-Transfer-Manager/update-manifest.json`

The manifest for application version `0.1.8` points to the matching Windows x64 ZIP on GitHub Releases and contains that release asset's SHA-256 digest.

## Update flow

1. Request the JSON release manifest over HTTPS.
2. Compare the manifest version with the version embedded in the application.
3. Download a release ZIP only when a newer version is available.
4. Calculate the downloaded ZIP's SHA-256 digest and compare it with the manifest.
5. Continue only when the digest matches.
6. Start the updater process.
7. Exit the original application so its executable is no longer locked.
8. Extract the package to a staging directory and locate `GTA-VI-Save-Transfer.exe`.
9. Keep the previous executable as `GTA-VI-Save-Transfer.exe.previous`.
10. Replace the executable and start the updated application.

The updater does not need to read, move, or modify source or destination save folders.

## Current release channel

- Current documented application version: `0.1.8`.
- Manifest URL: [update-manifest.json](https://xhybh.github.io/GTA-VI-Save-Transfer-Manager/update-manifest.json).
- Release assets: [GitHub Releases](https://github.com/xHYBH/GTA-VI-Save-Transfer-Manager/releases).
- Current release platform: Windows x64.

The release workflow is responsible for updating the manifest after publishing the matching release asset. Do not manually change the version, asset URL, or SHA-256 value independently of the actual published ZIP.

## Checksum terminology

SHA-256 verifies that the downloaded bytes match the digest published in the manifest. It detects corruption or unexpected changes relative to that manifest. It is **not a digital signature**, does not provide a signing identity, and should not be described as a signed release.

## Failure behavior

If the manifest cannot be reached, the downloaded file is incomplete, or the SHA-256 value does not match, the updater must stop without replacing the current executable. Keep the existing application and obtain releases only from the repository's official Releases page.

## Visual theme

The interface uses an original neon-inspired palette with midnight-blue backgrounds, magenta accents, cyan highlights, and sunset-orange details. The interface theme is separate from the update mechanism.
