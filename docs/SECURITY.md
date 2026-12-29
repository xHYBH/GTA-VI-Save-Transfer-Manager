# Security and privacy

This document describes the application's intended data boundaries and the experimental safety-hardening work. It is not a guarantee that every third-party runner or save format is safe or compatible.

## Local data boundaries

- Save scanning, parsing, backup, transfer, and restore are local operations.
- The application does not upload save files, user documents, runner settings, or personal files.
- The project does not include telemetry or analytics.
- The transfer workflow validates the source and destination save-root structure and rejects overlapping roots.
- Selected save versions are prepared in a staging directory on the destination filesystem before commit.
- If a transfer commit fails, committed versions are removed on a best-effort rollback path. A destination backup is created before staging.
- Backups include a SHA-256 manifest. Restore verifies every listed file, checks that the backup belongs to the selected destination runner, and creates a safety backup of the current destination first.
- Restore overwrites only files listed in the selected manifest; unrelated destination files are not deleted.
- Symbolic links are rejected during backup and unsafe restore paths are rejected.

Keep an independent backup of important saves. A filesystem failure, power loss, hardware fault, or external process can still interrupt operations; no software-only rollback can guarantee recovery from every failure mode.

## Network behavior

Normal save scanning, transfer, backup, and restore do not require network access. The optional update action is currently Windows-only and can:

1. Request the JSON manifest from the project's GitHub Pages site over HTTPS.
2. Accept only the expected Windows release-asset URL for this repository and version.
3. Download a package subject to a size limit.
4. Verify the downloaded ZIP using the SHA-256 digest in the manifest.
5. Extract only the expected application executable from the ZIP.

The checksum is an integrity comparison, not a digital signature. It does not independently authenticate the publisher. Download releases only from the official repository.

## Update replacement behavior

The updater compares numeric major/minor/patch version components rather than lexicographic strings. It waits for the original executable to become available, keeps the previous executable under a versioned backup name, and attempts to restore it if replacement or restart fails.

The updater does not update Linux builds. Linux packages must be obtained from the separate Linux release channel.

## User safety checklist

- Close the game and all relevant runners before scanning, transferring, or restoring.
- Keep a separate copy of important saves outside both runner directories.
- Confirm source and destination paths before transfer.
- Review the selected save rows before writing.
- Confirm that the destination backup exists before testing the transferred save.
- Restore only backups created by this application and stored in a location you trust.
- Never share save files, personal paths, or unredacted logs in a public issue.
- Do not bypass structural checks by renaming or editing save files.

## Validation limitations

Parser checks confirm only the structures and fields implemented by the application. They do not prove that a save is valid in every semantic sense or that it will load in every runner. In-game compatibility must be tested with the exact runner build. See Testing and verification.

## Reporting a security issue

Please do not publish sensitive save data, credentials, or private paths. Use the repository's Security tab for a private report when GitHub enables it for the repository. If private reporting is unavailable, contact the maintainer through a trusted private channel rather than attaching private files to a public issue.
