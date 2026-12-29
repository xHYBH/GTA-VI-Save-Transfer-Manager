# Security policy

Please do not publish save files, personal paths, credentials, or private logs in a public issue.

For security-sensitive behavior, use the repository's **Security** tab for a private report when GitHub enables it for this repository. If private reporting is unavailable, contact the maintainer through a trusted private channel instead of attaching sensitive material publicly.

The application is designed to keep save scanning, parsing, backup, transfer, and restore local. It does not upload save files or collect telemetry as part of its documented normal operation. The optional updater is Windows-only; it retrieves the release manifest over HTTPS, validates the expected release asset URL, and verifies the downloaded ZIP using SHA-256 before attempting replacement.

The transfer workflow validates the expected save-root structure, rejects overlapping source/destination paths, and checks that source bytes have not changed since scanning. It creates a destination backup before staged writes and attempts rollback if a commit fails. Backup restore verifies manifest paths and SHA-256 values and creates a safety backup of the current destination before overwriting matching files.

SHA-256 is an integrity check, not a digital signature. Rollback is best-effort and cannot guarantee recovery from every hardware, filesystem, or power failure. Read [docs/SECURITY.md](docs/SECURITY.md) for full data boundaries, update behavior, validation limitations, and user safety guidance.
