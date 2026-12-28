# Adytum Acceptance — Current Version

| Current version | Tag commit | Release | Status |
|---|---|---|---|
| **1.0.0** | `588d070` (annotated tag `1.0.0`) | [1.0.0](https://github.com/ntars/adytum/releases/tag/1.0.0) | current, verified 2026-12-28 |

> A `1.1.0` tag/Release was briefly created on 2026-12-28 and then reverted:
> it is **historical only** (tag and Release removed; local tag deleted). The
> only valid release is 1.0.0.

---

# Clean-Clone Acceptance — Adytum 1.0.0 (2026-12-28)

Run against a fresh `git clone --branch 1.0.0` of the repository
(annotated tag `1.0.0`, commit `588d070`) on macOS aarch64.

| Step | Command | Result |
|---|---|---|
| Clone | `git clone --branch 1.0.0 <repo> /tmp/adytum_100b` | ok (`588d070`) |
| Release build | `cargo build --release -p adytum-cli` | ok |
| Version | `target/release/adytum --version` | `adytum 1.0.0` |
| Workspace tests | `cargo test --workspace` | all pass, 0 failed |
| Golden gate | `python3 scripts/golden_gate.py` | 560 goldens, 0 problems |
| Cleanroom gate | `bash scripts/cleanroom_check.sh` | cleanroom: 0 problems |
| Claim gate | `bash scripts/verify_claims.sh` | consistent (1.0.0, 17 crates, 560 goldens) |
| Usability gate | `bash scripts/usability_gate.sh` | all checks passed |

CI and release: `CI 56033987961` (commit `588d070`) **success** (all 15 jobs);
Release workflow `56034024968` (tag `1.0.0` = `588d070`) **success**,
publishing `adytum-{Linux-X64,macOS-ARM64,Windows-X64}.tar.gz` and
`SHA256SUMS` on https://github.com/ntars/adytum/releases/tag/1.0.0.

U5 baseline measurements from the clean clone (limit = 2.0x baseline):
`scalar_loop_1e7` 7.337 ms / 15.0, `matmul_1000x1000` 25.994 ms / 51.1,
`fft_1024` 78.887 ms / 129.7, `csv_read_10mb` 20.749 ms / 38.1,
`str_concat_1e5` 1.237 ms / 2.3.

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
| Examples | `adytum run examples/ex*.m` (+ `disp(result)`) against self-authored expected outputs | 41/41 passed |
| MAT listing | `adytum mat ls <file.mat>` | lists size/class/bytes/name |
| C ABI | `make capi-smoke` | all checks passed |
| WASM glue | `scripts/build_wasm.sh` (wasm32 + wasm-bindgen 0.2.130) | ok |
| WASM REPL | `scripts/wasm_smoke.sh` (headless Chromium, `?smoke=1`) | all checks passed |
| Golden gate | `python3 scripts/golden_gate.py` | 560 goldens, 0 problems |
| Track T | `oracle run` — core/builtins/linalg/program/sparse/lang/toolbox/io/table/formats/plot/gpu | 100% (89/162/41/6/27/37/97/49/11 + formats 15 + plot 20 + gpu 6) |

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
| Latest golden gate | `python3 scripts/golden_gate.py` | 560 goldens, 0 problems |
| Cleanroom gate | `bash scripts/cleanroom_check.sh` | cleanroom: 0 problems |
| Claim gate | `bash scripts/verify_claims.sh` | consistent (1.0.0, 17 crates, 560 goldens) |
| Release check | `bash scripts/release_check.sh 1.0.0` | ok |
| Smoke suite | `adytum bench --suite smoke --json` | 11 / 11 |
| Track T suites | `adytum oracle run --suite <name> --json` | 12 suites, 560/560 (including plot and gpu) |
| Syntax corpus | `cargo test -p adytum-syntax` | 25 valid + 7 error cases pass |
| Direct script / shebang | `adytum script.m`, `#!/usr/bin/env adytum` | ok, no spurious `ans = []` |
| Installer | `bash scripts/install.sh --prefix /tmp/adt-install --no-build` + `adytum --version` | `adytum 1.0.0` |
| C ABI workspace API | `make capi-smoke` | all checks passed (set/delete/list/clear added) |
| Help | `adytum eval "help plot"`, `adytum help disp` | prints console help |

## Full gate re-verification — 2026-12-28 (later rounds)

| Step | Command | Result |
|---|---|---|
| Full CI gate | `make ci` | **exit 0** (fmt-check, lint, test, deny, cleanroom, bench, capi-smoke) |
| Golden gate | `python3 scripts/golden_gate.py` | 560 goldens, 0 problems |
| Claim gate | `bash scripts/verify_claims.sh` | consistent (1.0.0, 17 crates, 560 goldens) |
| Usability gate | `bash scripts/usability_gate.sh` | all checks passed (incl. U5b scale, U5c jit consistency) |
| Coverage baseline | `bash scripts/coverage.sh --floor 50` | adytum-syntax 65.79% |

## Release 1.0.0 assets (2026-12-28 later update)

Release 1.0.0 now carries `adytum-{Linux-X64,macOS-ARM64,Windows-X64}.tar.gz`,
`SHA256SUMS` and `sbom.json` (33,584 bytes, 119 components), uploaded via the
GitHub API after the workflow gained the SBOM step.

## CI green on main (2026-12-28)

CI run `52305750044` on main `e5f48b9` completed **success** (13 jobs:
rustfmt, clippy, test ubuntu/windows, release build ubuntu/windows, wasm32
check, bench smoke, bench regression gate, Track T golden, provenance and
cleanroom, license and advisories, C ABI smoke). Hosted macOS test/release
moved to `macos-ci.yml` (weekly/manual) because the hosted macOS runner queue
stalled on 2026-12-28.

## Remaining items (as of 2026-12-28 end of completion cycles)

| Card | Status | Why |
|---|---|---|
| A-15 JIT arrays / vector loops | not implemented | arrays/`Index`/`IndexSet` need a JIT value model beyond scalar `f64` (arrays still run on the VM; scalar JIT fast paths + consistency checks are in place: `scripts/jit_consistency.sh`, `jit.math_builtins`, smoke `jit_cases_passed = 5`) |
| MB-09 cryptographic release signing | blocked by environment | no `gpg`/`minisign`/`cosign` available locally, and secret key file paths (`.pem`/`.key`) are blocked by the sandbox secret-path rule; `SHA256SUMS` + `scripts/verify_sums.sh` and the SBOM asset are in place |

## A-15 partial evidence (2026-12-28 later)

`bench perf` hotspots now meet the A-15 wording "not slower than baseline":
`perf.vec_index_inc` ~74–77 ms (baseline ~75–82), `perf.cell_struct`
~22 ms (baseline ~78); smoke `jit_cases_passed` = 5 (≥ 4), and
`scripts/jit_consistency.sh` confirms identical verdicts with `ADYTUM_JIT=0`.
JIT array/Index support itself remains the open part.
