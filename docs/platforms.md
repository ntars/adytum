# Supported Platforms

Adytum targets macOS, Linux and Windows.

| Platform | Rust target | Status |
|---|---|---|
| macOS (Apple Silicon) | aarch64-apple-darwin | native development + `make ci` verified |
| macOS (Intel) | x86_64-apple-darwin | target installed; CI macOS runner |
| Linux (x86_64) | x86_64-unknown-linux-gnu | `cargo check --workspace` cross-check passes from macOS; CI ubuntu-latest runs the full test suite |
| Linux (aarch64) | aarch64-unknown-linux-gnu | `cargo check --workspace` cross-check passes from macOS |
| Windows (x86_64) | x86_64-pc-windows-msvc | `cargo check --workspace` cross-check passes from macOS; CI windows-latest runs the full test suite |

Notes:
- The CI matrix (`.github/workflows/ci.yml`) runs `cargo test --workspace`
  on ubuntu-latest, macos-latest and windows-latest, plus a release build
  matrix on the same three systems.
- `adytum-jit` (Cranelift) is host-only; wasm targets exclude it and run the
  VM. HDF5 is pure Rust (`hdf5-pure`), so no system HDF5 is required on any
  platform.
- The C ABI smoke (`make capi-smoke`) builds `libadytum` with the system C
  compiler; it is exercised in the `capi` CI job on Linux and locally on
  macOS.
- Android (aarch64-linux-android) is a Rust target in the local toolchain but
  is not a supported platform (no CI, no testing).

## CI evidence (2026-12-27)

All links point to GitHub Actions runs for `ntars/adytum`:

| Run | Commit | Result |
|---|---|---|
| [CI 52233987961](https://github.com/ntars/adytum/actions/runs/52233987961) | `588d070` | **success** — all 15 jobs (ubuntu/macos/windows test + release build, wasm32, clippy, fmt, deny, C ABI, Track T, provenance, bench) |
| [Release 52234024968](https://github.com/ntars/adytum/actions/runs/52234024968) | `588d070` (tag `1.0.0`) | **success** — Linux/macOS/Windows builds + wasm + publish (2026-12-28) |
| [CI 52150405100](https://github.com/ntars/adytum/actions/runs/52150405100) | `32ebc93` | **success** — all 15 jobs (earlier 1.1.0-tagged cycle, ~~reverted~~/historical only, superseded by the 1.0.0 re-release) |
| [Release 52150012788](https://github.com/ntars/adytum/actions/runs/52150012788) | `6a1a84f` (tag `1.1.0`) | **success** — Linux/macOS/Windows builds + wasm + publish (~~1.1.0~~ historical only, tag/release deleted; reverted to 1.0.0) |
| [CI 51907281417](https://github.com/ntars/adytum/actions/runs/51907281417) | `504f8ee` | **success** — ubuntu / macos / windows test + release build, wasm32, clippy, fmt, deny, C ABI, Track T, provenance, bench |
| [CI 51905506044](https://github.com/ntars/adytum/actions/runs/51905506044) | `c9914fa` | **success** |
| [CI 51902568810](https://github.com/ntars/adytum/actions/runs/51902568810) | `9f5d946` | **success** |
| [Release 51908182763](https://github.com/ntars/adytum/actions/runs/51908182763) | `504f8ee` (tag `1.0.0`) | **success** — Linux/macOS/Windows builds + wasm + publish |

Note: later pushes (`1debcf9`, `82af3a8`, `371b599`, `ceaca29`) had all 13 non-macOS jobs green; the two
`macos-latest` jobs were `cancelled` by GitHub after ~20 minutes in the runner queue
(see [CI 52107498821](https://github.com/ntars/adytum/actions/runs/52107498821)). This is an external runner
availability issue, not a test failure; the last full cross-platform green commit remains `504f8ee`.

## Release matrix (2026-12-29, MB2-07)

`.github/workflows/release.yml` builds five targets:
`ubuntu-latest` → `adytum-Linux-X64`, `ubuntu-24.04-arm` →
`adytum-Linux-ARM64`, `macos-latest` → `adytum-macOS-ARM64`, `macos-15-intel` →
`adytum-macOS-X64`, `windows-latest` → `adytum-Windows-X64`.
`scripts/adytumup.sh` is the multi-version installer (list-remote / install /
use / current, SHA256 + optional `.sig` verification).
