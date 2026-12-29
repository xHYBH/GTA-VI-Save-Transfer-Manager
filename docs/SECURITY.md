# Security and privacy

## Data boundaries

The application reads candidate save locations and the folders selected by the user. It writes backups and staged destination files locally. It does not upload save files, user documents, emulator settings, or telemetry.

The source save folder is never deleted or edited by the transfer workflow. Before a transfer, the destination is backed up with a SHA-256 manifest. The source payload is read into memory and copied into a new destination version.

## Network behavior

Normal scanning and transfer are local. The optional **Check for Updates** action can request a JSON release manifest and download a release ZIP over HTTPS. The ZIP is accepted only after SHA-256 verification. The current sandbox URL is temporary and must be replaced by a stable GitHub Releases URL before production distribution.

If the update server is unavailable, the application must leave all save data untouched and show a non-destructive status message.

## Process behavior

The updater is launched only after a verified package has been downloaded. The main process exits before the updater replaces the executable. The updater keeps the previous executable as a rollback copy and starts the replacement once. The application does not invoke PowerShell, CMD, shell scripts, or administrator-only actions.

## Release checklist

- Review `Cargo.lock` and dependency changes.
- Run `cargo fmt --all`, `cargo test`, and `cargo check`.
- Build the Windows x64 GUI executable.
- Inspect PE type and imports.
- Generate `checksums.txt`.
- Validate the ZIP with `unzip -t`.
- Publish only through a stable release channel after the temporary feed is removed.
