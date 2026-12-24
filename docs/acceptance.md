# Clean-Clone Acceptance — Adytum 1.0.0 (2026-12-23)

Run against a fresh `git clone --branch 1.0.0` of the local repository
(annotated tag `1.0.0`, includes the v7.3 fixes and blocked matmul kernel) on macOS aarch64 (Chrome, warmed cargo
cache, `CARGO_NET_OFFLINE=true`; no external oracle or foreign corpus).

| Step | Command | Result |
|---|---|---|
| Clone | `git clone --branch 1.0.0 <repo> /tmp/adytum_100` | ok |
| Release build | `cargo build --release --locked -p adytum-cli` | ok, 1m10s |
| Version | `target/release/adytum --version` | `adytum 1.0.0` |
| Examples | `adytum run examples/ex0*.m` (+ `disp(result)`) against self-authored expected outputs | 6/6 passed |
| MAT listing | `adytum mat ls <file.mat>` | lists size/class/bytes/name |
| C ABI | `make capi-smoke` | all checks passed |
| WASM glue | `scripts/build_wasm.sh` (wasm32 + wasm-bindgen 0.2.130) | ok |
| WASM REPL | `scripts/wasm_smoke.sh` (headless Chromium, `?smoke=1`) | all checks passed |
| Golden gate | `python3 scripts/golden_gate.py` | 299 goldens, 0 problems |
| Track T | `oracle run` — core/builtins/linalg/program/sparse/lang/toolbox/io/table | 100% (89/72/41/6/12/29/24/17/6) |

Notes:
- `examples/wasm/pkg` is generated (gitignored); the two WASM steps rebuild it
  from source in the clean clone.
- Local annotated tag `1.0.0` exists; pushing the branch/tag and publishing the
  GitHub Release remain gated on external push access.
