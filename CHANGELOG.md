# Changelog

## 0.1.6

- Fixed Arabic layout direction using a dedicated right-to-left interface layout.
- Exposed only reviewed translations in the language selector until the remaining languages are fully translated.
- Added translated title and subtitle text and removed misleading English-only language options.
- Kept save names, titles, filenames, paths, and all game data outside the translation layer.

## 0.1.5

- Added an in-app language selector for 12 major languages.
- Added Arabic and Simplified Chinese interface translations with English fallback coverage.
- Kept save names, filenames, paths, and game data exactly as provided by the save files.
- Refined the GTA VI-inspired palette into a calmer navy, cyan, and warm accent theme.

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
