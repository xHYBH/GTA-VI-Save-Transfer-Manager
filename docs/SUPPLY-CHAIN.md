# Supply-chain and release provenance

## Controls added in the experimental branch

- GitHub Actions CI runs formatting, tests, compilation checks, and release-mode builds on Ubuntu and Windows.
- Release workflows use read-only repository permissions by default and request contents: write only inside the release workflow job.
- Core GitHub Actions used for checkout and artifact upload are pinned to commit SHAs.
- Dependabot checks Cargo dependencies and GitHub Actions weekly.
- Release workflows run formatting, tests, and compilation checks before packaging.
- Release workflows generate a CycloneDX JSON SBOM using cargo-cyclonedx 0.5.10 include it in each platform's portable archive as sbom.cdx.json, and attach it as a separate GitHub Release asset.

## Not yet implemented

The following items remain release-engineering work and must not be described as completed:

- Authenticode signing for Windows executables.
- A verifiable signing identity for release manifests or update packages.
- Automated vulnerability policy thresholds and a documented security response SLA.

SHA-256 checksums detect byte mismatches against the published manifest but are not a substitute for digital signatures or trusted provenance.

## Maintainer checklist

Before enabling signing, document the exact toolchain, signing identity, key custody, artifact generation command, and verification procedure. Never commit private signing keys or certificates to the repository.
