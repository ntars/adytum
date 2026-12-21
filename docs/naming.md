# Adytum Naming Specification

> What this file solves: records the project name, its rationale, the collision checks performed before adoption, and the naming and metadata conventions applied across the repository.

## 1. Project Name

| Field | Value |
| --- | --- |
| Name | `adytum` |
| Chinese display name | 洞渊 |
| Repository | `https://github.com/ntars/adytum` |
| Type | Latin noun (adytum: the innermost chamber of a temple; "the deepest place") |
| Characters | Lowercase ASCII letters only, 6 characters |
| Rationale | The runtime keeps all evaluation inside one engine; "innermost depth" names the core callers never touch directly |
| CLI name | `adytum` |
| Crate prefix | `adytum-` |

The name was adopted on 2026-12-18 after collision checks. Registration status (2026-12-21): `adytum.dev` is taken by a third party (whois ACTIVE); GitHub org `adytum`, crates.io/npm/PyPI `adytum` are free at last check; no registrations have been completed yet. Alternatives retained if a rename is ever needed: `penetrale`, `virgula`.

## 2. Uniqueness Checks (2026-12-18)

| Namespace | Result |
| --- | --- |
| GitHub user `adytum` | Free (404; a few unrelated small repositories use the name) |
| npm `adytum` | Free |
| PyPI `adytum` | Free |
| crates.io `adytum` | Free |

## 3. Repository Metadata Rules

- **Description (bilingual merged format)**: English first (primary audience), then Simplified Chinese, separated by ` | `.
  `A MATLAB-compatible .m runtime in Rust for engineers: MIT, single binary, differential-tested against Octave | 给工程师的 Rust MATLAB 兼容运行时：运行 .m 文件、MIT 许可、单一二进制、与 Octave 逐值对拍`
- **Topics** (lowercase English, hyphenated, maximum 20): `cli`, `differential-testing`, `interpreter`, `linear-algebra`, `matlab`, `matlab-compatible`, `mit-license`, `numerical-computing`, `octave`, `runtime`, `rust`, `scientific-computing`.
- The README header block, the README.zh-CN.md header block, the GitHub About description and this file must state the same description and topics.

## 4. File and Document Conventions

| Item | Convention |
| --- | --- |
| Primary README | `README.md` (English, primary audience) |
| Secondary README | `README.zh-CN.md` (Simplified Chinese) |
| Root community files | `LICENSE`, `THIRD-PARTY.md`, `CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, `CHANGELOG.md` |
| Architecture and process docs | `docs/architecture.md`, `docs/api.md`, `docs/compat.md`, `docs/naming.md`, `docs/release.md`, `docs/adr/` |
| Issue/PR templates | `.github/ISSUE_TEMPLATE/*.yml`, `.github/PULL_REQUEST_TEMPLATE.md` |
| Crates | `adytum-<layer>` under `crates/adytum-<layer>/` |
| Version strings | Pure `major.minor.patch` for releases; `-alpha.N`, `-beta.N`, `-rc.N` for pre-releases; tags carry no `v` prefix |

## Related Files

- Repository description and topic rules: [sopbook 项目命名规范](https://github.com/ntars/sopbook/blob/main/locales/zh-CN/项目命名规范.md)
- Version and tag rules: [docs/release.md](./release.md)
- License obligations: [THIRD-PARTY.md](../THIRD-PARTY.md)
