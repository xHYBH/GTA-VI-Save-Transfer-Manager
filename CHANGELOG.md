# Changelog

All notable project changes are documented here. This changelog tracks the application and repository; documentation-only maintenance does not change the application version.

## 0.1.10

- Reorganized the interface with a scrollable main workspace so the complete save library remains accessible.
- Moved UPDATE STATUS below the save library and kept TRANSFER STATUS next to transfer controls.
- Added horizontal scrolling for wide save-library data and numeric update-version comparison.

## Unreleased

- Improved the README download path, safety guidance, and structural-validation wording.
- Aligned update, security, package, and release documentation with the GitHub Pages manifest and version 0.1.8.
- Expanded the project landing page and added FAQ and localization-planning documentation.
- Added GitHub issue forms and a pull request template.
- Reserved screenshot locations for maintainer-provided application images; no screenshots were fabricated.

## 0.1.9

- Fixed save-transfer corruption by copying the complete original save-version directory byte-for-byte, including `0`, `1`, `manifest`, and additional files.
- Added post-copy verification to ensure the copied `0` file matches the scanned source data before installation.
- Added a regression test covering complete save-version copying and nested files.

## 0.1.8

- Added the GTA VI reference artwork as the application identity and bundled asset.
- Embedded the custom multi-size icon directly into the Windows executable resources.
- Applied the local Vice City-inspired purple, magenta, electric-blue, and sunset-orange theme.
- Added the `image` and Windows resource build dependencies required by the new identity design.
- Kept the English-only interface and preserved save names, filenames, paths, and game data unchanged.

## 0.1.7

- Removed the in-app localization system and restored the reviewed English-only interface.
- Kept save names, titles, filenames, paths, and all game data exactly as provided by the game.
- Preserved the permanent GitHub Pages update source and SHA-256 verification.

## 0.1.4

- Replaced the temporary Sandbox update endpoint with a permanent GitHub Pages manifest.
- Added a public project landing page and documented release download path.
- Added a GitHub Pages deployment workflow.

## 0.1.3

- Added a new temporary update channel after the original sandbox endpoint became unavailable.
- Improved update-network error messages instead of exposing raw HTTP errors.
- Kept SHA-256 verification and staged updater replacement.
- Preserved the neon Vice City-inspired theme and portable package layout.

## 0.1.2

- Added the updater process flow that exits the original application before replacing the executable.
- Added previous-executable rollback copy.

## 0.1.1

- Added the organized source/destination path cards.
- Added known runner selection and all-drive discovery.
- Added the neon theme, backups, save classification, progress display, and portable package documentation.
