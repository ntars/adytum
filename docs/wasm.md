# WASM Build (M6)

- Target: `wasm32-unknown-unknown`.
- `adytum-jit` (Cranelift) is host-only: `adytum-vm` and `adytum-bench` gate the
  JIT dependency behind `cfg(not(target_arch = "wasm32"))`, so on wasm the
  bytecode VM is the only execution backend (`Session::jit_compiled_count()`
  returns 0).
- Check command (CI): `cargo check --workspace --exclude adytum-jit --target wasm32-unknown-unknown`.
- Release build:

  ```sh
  cargo build --release -p adytum-cli --target wasm32-unknown-unknown
  ```

## Size report (2026-12-20)

| Artifact | Size |
|---|---|
| `target/wasm32-unknown-unknown/release/adytum.wasm` (profile: lto=thin, strip=true) | 23,125 bytes |

The browser REPL is optional in the checklist and not built yet; the CLI's
stdio/file paths compile for wasm but have no browser shim.
