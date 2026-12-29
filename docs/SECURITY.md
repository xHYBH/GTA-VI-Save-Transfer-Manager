# Security and privacy

This document describes the application's intended data boundaries and update behavior. It is not a guarantee that every third-party runner or save format is safe or compatible.

## Local data boundaries

- The application inspects candidate save locations and folders selected by the user.
- Save parsing, backup creation, and transfer are local operations.
- The transfer workflow reads from the source and writes staged data to the destination.
- The source save folder is not intentionally edited or deleted by the transfer workflow.
- Destination data is backed up before transfer, with a SHA-256 manifest.
- The application does not upload save files, user documents, runner settings, or personal files.
- The project does not include telemetry or analytics.

Keep an independent backup of important saves. Do not use a single copy of valuable save data as a test fixture.

## Network behavior

Normal save scanning and transfer do not require network access. The optional **Check for Updates** action can:

1. Request the JSON manifest from the project's GitHub Pages site over HTTPS.
2. Download the corresponding GitHub Release ZIP if the manifest reports a newer version.
3. Verify the downloaded ZIP using the SHA-256 digest in the manifest.

The checksum is an integrity comparison, not a digital signature. It does not independently authenticate the publisher. Download releases only from the official repository.

## Process behavior

The updater is launched only after the package has been downloaded and its checksum has been verified. The main application exits before the updater replaces the executable. The updater retains the previous executable as a rollback copy and starts the replacement process.

The application documentation states that it does not invoke PowerShell, CMD, shell scripts, or administrator-only actions.

## User safety checklist

- Close the game and all relevant runners before scanning or transferring.
- Keep a separate copy of important saves outside both runner directories.
- Confirm source and destination paths before transfer.
- Review the selected save rows before writing.
- Confirm that the destination backup exists before testing the transferred save.
- Never share save files, personal paths, or unredacted logs in a public issue.
- Do not bypass structural checks by renaming or editing save files.

## Validation limitations

Parser checks confirm only the structures and fields implemented by the application. They do not prove that a save is valid in every semantic sense or that it will load in every runner. In-game compatibility must be tested with the exact runner build. See [Testing and verification](TESTING.md).

## Reporting a security issue

Please do not publish sensitive save data, credentials, or private paths. Use the repository's **Security** tab for a private report when GitHub enables it for the repository. If private reporting is unavailable, contact the maintainer through a trusted private channel rather than attaching private files to a public issue.

## Release checklist

- Review dependency and lockfile changes.
- Run `cargo fmt --all -- --check`, `cargo test`, and `cargo check`.
- Build the intended Windows x64 executable.
- Inspect the executable type and imports.
- Generate and review `checksums.txt`.
- Validate the final ZIP archive.
- Confirm the GitHub Release asset and update manifest refer to the same version and SHA-256 digest.
- Verify that the update workflow stops safely when verification fails.
