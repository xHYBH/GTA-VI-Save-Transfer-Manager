# Contributing

Thank you for considering a contribution. Keep changes focused, testable, and consistent with the application's data-safety principles.

## Safety and compatibility rules

- Never modify or delete source saves.
- Validate the expected save structure before transfer.
- Add or update tests for parser and transfer behavior.
- Keep user-facing documentation synchronized with the actual UI, package, and version.
- Do not add telemetry, analytics, cloud save uploads, or hidden network behavior.
- Do not claim in-game compatibility until it has been tested on the exact target runner build.
- Do not present path candidates as certified runner support.
- Do not claim a platform or language is supported until it is present in a published, tested release.

## Development setup

1. Install a Rust toolchain compatible with `Cargo.toml`.
2. Clone the repository.
3. Review the project structure and current changelog before changing behavior.
4. Run the existing checks before editing so that pre-existing failures can be distinguished from new ones.

## Checks before submitting

```bash
cargo fmt --all -- --check
cargo test
cargo check
```

For a Windows x64 GNU cross-build, the documented command is:

```bash
cargo build --release --target x86_64-pc-windows-gnu
```

Do not claim that a build or manual test passed unless you actually ran it on the relevant environment.

## Documentation changes

When changing user-visible behavior, review the README and the relevant files under `docs/`. Keep the version, release asset, update manifest, and package documentation consistent. Use the issue forms for bug reports and feature requests.

## Pull requests

- Explain the problem and the intended behavior.
- List the files or areas changed.
- Include test commands and their actual results.
- Mention any platform, runner, or in-game testing that remains outstanding.
- Do not attach personal save files, credentials, or unredacted private paths.


## Continuous integration

Pull requests should pass the repository CI workflow on Ubuntu and Windows. The workflow runs formatting, unit tests, compilation checks, and a release-mode build. Do not bypass a failing check without documenting the reason and obtaining maintainer review.
