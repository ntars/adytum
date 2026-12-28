# Governance

Adytum is a self-developed MIT project (see `LICENSE`, `CONTRIBUTING.md`).

## Roles

- **Maintainer**: merges changes, cuts releases, signs off on compatibility
  statements.
- **Contributor**: opens issues and pull requests against `main`.
- **Security reporter**: follows `SECURITY.md` for private disclosure.

## Decision making

- Architecture decisions are recorded as ADRs in `docs/adr/`
  (`0001-rust.md`, `0002-mit-license.md`, `0003-bytecode-vm-first.md`, ...).
- Larger behaviour changes go through an RFC in `docs/rfc/` using
  `docs/rfc/0001-template.md`; an RFC moves `draft → accepted → implemented`
  (or `rejected`) and is linked from the PR.
- Issue templates live in `.github/ISSUE_TEMPLATE/` (bug report, feature
  request, config) and `.github/PULL_REQUEST_TEMPLATE.md`.

## Release authority

Only maintainers push tags and publish GitHub releases; the release
workflow runs `scripts/release_check.sh <tag>` before publishing
(`docs/release-process.md`).
