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

## Size report (2026-12-25)

| Artifact | Size | Gate |
|---|---|---|
| `examples/wasm/pkg/adytum_wasm_bg.wasm` (`--release`, wasm-bindgen output) | 1,742,500 bytes raw / 605,108 gzip | raw <= 3,000,000 and gzip <= 1,000,000 |

`scripts/build_wasm.sh` builds the release profile, runs wasm-bindgen and
enforces the size gate (a debug build fails the gate). CI's `wasm32 check`
job runs the same release size gate. Pass `--debug` to `build_wasm.sh` for a
local unoptimised build (gate skipped).

The browser REPL bindings live in `adytum-wasm` (see below); the CLI's
stdio/file paths compile for wasm but have no browser shim.

## Browser REPL (`adytum-wasm`, 2026-12-21)

- Crate `adytum-wasm` (cdylib+rlib) exports a persistent REPL:
  `eval(code) -> String` and `workspace_size()`, wrapped with
  `wasm-bindgen` as `WasmRepl` on wasm.
- Page: `examples/wasm/index.html` (expects the wasm-bindgen glue as
  `adytum_wasm.js`).
- Verified: native test `repl_evaluates_and_keeps_state` passes;
  `cargo build -p adytum-wasm --target wasm32-unknown-unknown` produces
  `adytum_wasm.wasm` (debug, ~21 MB unoptimised)).

## Glue and smoke (2026-12-21)

- `scripts/build_wasm.sh` builds `adytum-wasm` in release for `wasm32-unknown-unknown` and runs
  `wasm-bindgen --target web --out-dir examples/wasm/pkg` (wasm-bindgen CLI 0.2.130).
- `examples/wasm/index.html` imports `./pkg/adytum_wasm.js`; serve `examples/wasm/`
  over a local HTTP server (ES modules do not load from `file://`).
- Headless smoke (node, `--target nodejs` glue): `WasmRepl.eval` returns console
  output (`x = 2 + 3; disp(x)` → `5`), workspace persists across calls
  (`y = x * 2` → `10`), errors surface (`UndefinedFunction`), and
  `workspace_size()` reports 2. Result: "wasm smoke: all checks passed".
- Debug wasm is ~14 MB unoptimised (wasm-bindgen output); a release/profiled
  build and a size gate are still open.

## String output and REPL parity

- `WasmRepl.eval` returns the same console text as the native `Session`:
  `disp`, `printf`-style output and string display all go through
  `adytum_builtins::display`, so native and wasm builds agree (unit test
  `repl_evaluates_and_keeps_state` covers `disp` of numeric and string values
  on the native target).

## Real browser smoke (2026-12-23)

`scripts/wasm_smoke.sh` serves `examples/wasm/` over HTTP, opens
`index.html?smoke=1` in headless Chromium (`--virtual-time-budget=20000`),
and asserts `data-smoke="ok"`. Checks: `eval('1 + 1')` → output contains 2,
workspace persistence (`x = 6 * 7; disp(x)` → 42), error display
(`UndefinedFunction`), string display (`"hi"`), and `workspace_size()`.
Result: "wasm smoke: all checks passed (headless Chromium)".
