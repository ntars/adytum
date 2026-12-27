# Clean-Clone Acceptance — Adytum 1.1.0 (2026-12-28)

Run against a fresh `git clone --branch 1.1.0` of the repository
(annotated tag `1.1.0`, commit `6a1a84f`) on macOS aarch64.

| Step | Command | Result |
|---|---|---|
| Clone | `git clone --branch 1.1.0 <repo> /tmp/adytum_110` | ok (`6a1a84f`) |
| Release build | `cargo build --release -p adytum-cli` | ok |
| Version | `target/release/adytum --version` | `adytum 1.1.0` |
| Workspace tests | `cargo test --workspace` | all pass, 0 failed |
| Golden gate | `python3 scripts/golden_gate.py` | 464 goldens, 0 problems |
| Cleanroom gate | `bash scripts/cleanroom_check.sh` | cleanroom: 0 problems |
| Claim gate | `bash scripts/verify_claims.sh` | consistent (1.1.0, 15 crates, 464 goldens) |
| Usability gate | `bash scripts/usability_gate.sh` | all checks passed |

CI and release: `CI 52150405100` (commit `32ebc93`) status **success** (all 15
jobs); Release workflow `52150012788` (tag `1.1.0` = `6a1a84f`) **success**,
publishing `adytum-{Linux-X64,macOS-ARM64,Windows-X64}.tar.gz` and
`SHA256SUMS` on https://github.com/ntars/adytum/releases/tag/1.1.0.

U5 baseline measurements from the clean clone (limit = 2.0x baseline):
`scalar_loop_1e7` 6.583 ms / 15.0, `matmul_1000x1000` 27.831 ms / 51.1,
`fft_1024` 89.605 ms / 129.7, `csv_read_10mb` 20.751 ms / 38.1,
`str_concat_1e5` 1.195 ms / 2.3.

---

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
| Golden gate | `python3 scripts/golden_gate.py` | 464 goldens, 0 problems |
| Track T | `oracle run` — core/builtins/linalg/program/sparse/lang/toolbox/io/table/formats | 100% (89/107/41/6/27/37/97/43/11 + formats 6) |

Notes:
- `examples/wasm/pkg` is generated (gitignored); the two WASM steps rebuild it
  from source in the clean clone.
- The annotated `1.0.0` tag and the GitHub Release
  (https://github.com/ntars/adytum/releases/tag/1.0.0) were published from CI;
  the release carries `adytum-{Linux-X64,macOS-ARM64,Windows-X64}.tar.gz`,
  `SHA256SUMS` and a WASM package.

## Post-release verification — 2026-12-25 (main after 1.0.0)

| Gate / step | Command | Result |
|---|---|---|
| Workspace tests | `cargo test --workspace` | 224 tests passed, 0 failed |
| Latest golden gate | `python3 scripts/golden_gate.py` | 464 goldens, 0 problems |
| Cleanroom gate | `bash scripts/cleanroom_check.sh` | cleanroom: 0 problems |
| Claim gate | `bash scripts/verify_claims.sh` | consistent (1.1.0, 15 crates, 464 goldens) |
| Release check | `bash scripts/release_check.sh 1.0.0` | ok |
| Smoke suite | `adytum bench --suite smoke --json` | 8 / 8 |
| Track T suites | `adytum oracle run --suite <name> --json` | 10 suites, 464/464 |
| Syntax corpus | `cargo test -p adytum-syntax` | 25 valid + 7 error cases pass |
| Direct script / shebang | `adytum script.m`, `#!/usr/bin/env adytum` | ok, no spurious `ans = []` |
| Installer | `bash scripts/install.sh --prefix /tmp/adt-install --no-build` + `adytum --version` | `adytum 1.0.0` |
| C ABI workspace API | `make capi-smoke` | all checks passed (set/delete/list/clear added) |
| Help | `adytum eval "help plot"`, `adytum help disp` | prints console help |
