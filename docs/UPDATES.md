# Updates

The main window includes **Check for Updates**.

## Update flow

1. Request a small JSON manifest.
2. Compare the manifest version with the embedded version.
3. Download a ZIP only when a newer version is available.
4. Verify the ZIP SHA-256 checksum.
5. Start the updater process.
6. Exit the original application immediately.
7. Wait for the original executable to unlock.
8. Extract to a staging directory and locate `GTA-VI-Save-Transfer.exe`.
9. Keep the old executable as `GTA-VI-Save-Transfer.exe.previous`.
10. Replace the executable and start exactly one new process.

The source and destination save folders are not involved in the update operation.

## Current channel

Version `0.1.4` reads the manifest from the permanent GitHub Pages site at `https://xhybh.github.io/GTA-VI-Save-Transfer-Manager/update-manifest.json`. The Windows release workflow generates the manifest from the actual ZIP asset and SHA-256 value after publishing each tagged release, then pushes the change to `main` for Pages deployment.

## Visual theme

The interface uses an original neon Vice City-inspired palette: midnight blue backgrounds, magenta accents, cyan highlights, and sunset orange details. It does not bundle Rockstar artwork or logos.
