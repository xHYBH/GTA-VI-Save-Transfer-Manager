# Security policy

Please do not publish save files, personal paths, credentials, or private logs in a public issue.

For security-sensitive behavior, use the repository's **Security** tab for a private report when GitHub enables it for this repository. If private reporting is unavailable, contact the maintainer through a trusted private channel instead of attaching sensitive material publicly.

The application is designed to keep save scanning, parsing, backup, and transfer local. It does not upload save files or collect telemetry as part of its documented normal operation. The optional updater retrieves a release manifest and may download a release ZIP over HTTPS; it verifies the ZIP using SHA-256.

SHA-256 is an integrity check, not a digital signature. Read [docs/SECURITY.md](docs/SECURITY.md) for data boundaries, update behavior, validation limitations, and user safety guidance.
