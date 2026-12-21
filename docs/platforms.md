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
