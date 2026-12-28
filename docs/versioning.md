# Versioning and compatibility policy

Adytum follows Semantic Versioning (`MAJOR.MINOR.PATCH`) without a `v`
prefix. The single source of truth is `Cargo.toml` →
`workspace.package.version`; README, CHANGELOG, git tags and release assets
must agree with it.

## Rules

- **Tags**: numeric only (`1.0.0`, never `v1.0.0`), annotated tags, annotated
  commit must be contained in `origin/main`.
- **Pre-releases**: `1.0.0-rc.1`, `1.0.0-beta.N`, `1.0.0-alpha.N`; validated
  pre-releases are followed by the same number as a final release.
- **Breaking changes**: require a new `MAJOR` version. Any `BREAKING` marker
  in `CHANGELOG.md` is rejected by `scripts/verify_claims.sh` unless the
  version is a major release (`X.0.0`).
- **Deprecation**: a feature marked deprecated stays available for at least
  one minor release before removal.
- **1.x stability promise**: the `.m` language surface, the CLI
  (`eval`/`run`/`parse`/`oracle`/`bench`/`mat`/`mlx`/`formats` subcommands),
  the C ABI (`ADYTUM_ABI_VERSION = 2`) and the WASM bindings are stable
  across 1.x; additions are allowed, removals require a major version.

## Checks

```sh
bash scripts/release_check.sh --all   # version + tag + CHANGELOG consistency
bash scripts/verify_claims.sh         # README/doc numbers vs repository
```

`scripts/verify_claims.sh` asserts the version is `X.Y.Z` semver without a
leading `v`, that `CHANGELOG.md` has an `[Unreleased]` section and that
`BREAKING` only appears on a major version.
