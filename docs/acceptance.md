# Clean-Clone Acceptance (1.0.0-rc.1, 2026-12-23)

Run against a fresh `git clone` of the local repository (commit `1ee9207`,
working tree clean) on macOS aarch64 (Node 26, Octave 11.3.0, Chrome).

| Step | Command | Result |
|---|---|---|
| Clone | `git clone <repo> /tmp/adytum_clean` | ok (`1.0.0-rc.1`) |
| Release build | `CARGO_NET_OFFLINE=true cargo build --release --locked -p adytum-cli` | ok, 1m10s |
| Version | `target/release/adytum --version` | `adytum 1.0.0-rc.1` |
| Examples | `adytum run examples/ex0*.m` + `disp(result)` vs Octave | 6/6 identical (after 1e-4 display fix) |
| MAT listing | `adytum mat ls <file.mat>` | lists size/class/bytes/name |
| C ABI | `make capi-smoke` | all checks passed |
| WASM REPL | `scripts/wasm_smoke.sh` (headless Chromium) | all checks passed |
| Track T | `oracle run` for core/builtins/linalg/program/sparse/lang/toolbox/io/table | 100% (89/72/41/6/12/29/18/15/6) |
| Golden gate | `scripts/golden_gate.py` | 288 goldens, 0 problems |

Notes:
- The final `1.0.0` version bump, annotated tag and GitHub Release remain
  gated on external push access (account visibility); everything else is
  reproducible from a clean clone without network (`--locked` with a warmed
  cargo cache).
