> 已停用：本项目**不使用 git tag 与 GitHub Release**（内部版本固定 1.0.0）。以下流程仅作历史记录保留，不再执行。

# Adytum Release Process

> What this file solves: defines version numbers, tag format, changelog rules, pre-release checks, the release procedure and rollback for Adytum.

## 1. Version Rules

- The single source of truth is `workspace.package.version` in the root `Cargo.toml`.
- Released versions are pure `major.minor.patch`; pre-release versions use `-alpha.N`, `-beta.N`, or `-rc.N` (`N` starts at 1).
- Git tags use the same string with no `v` prefix and must be annotated.
- Semantic versioning: breaking change → major, feature → minor, fix → patch.
- The crates are not published to crates.io yet; the `adytum` binary is the deliverable.

## 2. Changelog

- `CHANGELOG.md` follows Keep a Changelog and lists user-visible changes with dates.
- Unfinished work stays in the milestone checklists; every user-visible change adds an entry under `## [Unreleased]`.
- Parse/evaluation behaviour changes are also recorded in `docs/compat.md`.
- Breaking changes use `feat!:` or `BREAKING CHANGE:` in the commit and include migration steps.

## 3. Pre-Release Checklist

Before tagging, all of the following must hold:

1. `git status` is clean; no secrets, large files, or sync-client temp files are tracked.
2. Local gates pass: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`.
3. CI is green on the ubuntu / macOS / windows test matrix.
4. `adytum bench --suite smoke --json` passes; `bench/README.md` is updated if scores changed.
5. `README.md`, `README.zh-CN.md`, `CHANGELOG.md` and `docs/compat.md` agree on the version and status.
6. `THIRD-PARTY.md` matches `Cargo.lock` when dependencies changed.

## 4. Tag and Release

```bash
git tag -a 1.0.0-alpha.2 -m "prerelease: 1.0.0-alpha.2"
git push origin 1.0.0-alpha.2
```

- Only annotated numeric tags (no `v` prefix) are release tags.
- Releases are built and published automatically by `.github/workflows/release.yml` on numeric tags (`1.0.0`, `1.0.0-rc.1`): Linux/macOS/Windows tarballs, `SHA256SUMS` and a WASM package are attached and the release body is taken from `CHANGELOG.md`.
- Before tagging run `bash scripts/release_check.sh <version>`: the tag must be annotated, the version must match `Cargo.toml`/README/CHANGELOG, the tag commit must be in `origin/main`, and the cleanroom/claim gates must pass. The publish job re-runs the same check.
- Release notes are taken from the matching `CHANGELOG.md` section; do not invent numbers that are not backed by recorded gates.

## 5. Post-Release Verification

- Confirm `adytum --version` matches the tag and README badge/version text.
- Verify the GitHub About description and topics still match `docs/naming.md`.
- Confirm `docs/compat.md` lists the features actually exercised by the release.

## 6. Rollback and Incident Handling

- For a bad release, publish a fix version; never rewrite published tags or force-push `main`.
- If a secret is committed: rotate it immediately, clean history with `git filter-repo`, and disclose the incident; a deletion-only commit is not sufficient.
- Vulnerability reports follow `SECURITY.md` through GitHub Security Advisories.

## Related Files

- Naming and metadata: [docs/naming.md](./naming.md)
- Compatibility matrix: [docs/compat.md](./compat.md)
- Architecture: [docs/architecture.md](./architecture.md)
- Changelog: [CHANGELOG.md](../CHANGELOG.md)

Release workflow: `.github/workflows/release.yml` builds macOS/Linux/Windows archives plus a WASM REPL package, emits SHA256SUMS and creates a draft GitHub Release from the changelog.
