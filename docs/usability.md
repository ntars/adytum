# Usability Ledger

Adytum is judged by whether an engineer can pick it up and use it for real
`.m` work, not only by the size of the feature list. This page records the
user-facing acceptance checks and the capabilities that go beyond the
reference product.

Run the automated gate:

```sh
bash scripts/usability_gate.sh   # exits 0 when every check passes
```

## 1. User acceptance checks (U1-U6)

| Area | Command | Verified on 2026-12-25 |
|---|---|---|
| U1 direct use from the shell | `adytum --version`, `adytum eval "disp(2+3)"`, `adytum script.m`, shebang `#!/usr/bin/env adytum` | ok (see `scripts/usability_gate.sh`) |
| U2 core language and math | classdef objects, matrix solve `x = A \ b`, struct-array indexed assignment | ok |
| U3 data and strings | `regexp('a1b22','[0-9]+','match')`, `class("abc") == "string"`, `table('A', [1;2])`, `readmatrix('a.xlsx')` | ok |
| U4 help and errors | `help plot`, `adytum help disp`, `run` no longer prints a spurious `ans = []` | ok |
| U5 performance harness | `adytum bench --suite smoke --json` → 7/7; `--suite perf --json` → 9/9 (see §3) | ok |
| U6 regression gate | `adytum oracle run --suite <name>` → 9 suites, 408/408 goldens | ok |

## 2. Beyond-the-reference capabilities

| # | Capability | Evidence | Status |
|---|---|---|---|
| 1 | Single binary, no runtime dependency | `otool -L target/release/adytum` → only `libiconv` and `libSystem` (system libraries) | yes |
| 2 | MIT license | `LICENSE`; `cargo deny check` (permissive allowlist in `deny.toml`) | yes |
| 3 | No license fee, no activation | MIT; the runtime does not phone home or read a license file | yes |
| 4 | Browser REPL via WASM | `scripts/build_wasm.sh` (release, 1.74 MB raw / 605 KB gzip); `scripts/wasm_smoke.sh` (headless Chromium) | yes |
| 5 | Embeddable C ABI | `include/adytum.h`, `libadytum` (cdylib/staticlib): eval/get/set/delete/list/clear/run_file, ABI version 2 | yes |
| 6 | Deterministic self-developed golden corpus | `scripts/golden_gate.py` → 408 goldens, 0 problems; `adytum oracle run` 408/408 | yes |
| 7 | Direct script invocation | `adytum file.m`, shebang line accepted by the lexer; `adytum run file.m` prints no spurious `ans =` | yes |
| 8 | Machine-readable reports | `bench --json`, `oracle run --json`, `parse --json` (`adytum.*/v1` schemas) | yes |
| 9 | Open, auditable provenance | public repository; `docs/provenance.md` + `scripts/cleanroom_check.sh` | yes |
| 10 | Cross-platform builds | GitHub Release 1.0.0 assets: `adytum-Linux-X64`, `adytum-macOS-ARM64`, `adytum-Windows-X64` tarballs + `SHA256SUMS` | yes |

## 3. Performance snapshot (Apple Silicon, 18 CPUs, release build)

`adytum bench --suite perf --json` (2026-12-25, duration ≈ 0.38 s):

| Case | Time |
|---|---|
| `perf.scalar_loop_1e7` | ~7 ms |
| `perf.vec_index_inc` | ~95 ms |
| `perf.fibonacci_recursive` | ~149 ms |
| `perf.matmul_1000x1000` | ~28 ms |
| `perf.sum_vector_1e6` | ~0.9 ms |
| `perf.string_concat` | ~0.5 ms |
| `perf.cell_struct` | ~114 ms |
| `perf.linalg_solve` | ~0.2 ms |
| `perf.string_ops` | ~1.8 ms |

These are wall-clock numbers from one machine; treat them as a regression
baseline rather than a benchmark claim.

## 4. Known gaps

See `docs/compat.md` for the tested compatibility surface and
`docs/architecture.md` for crate boundaries. CSV text I/O is covered by
`readmatrix`/`writematrix` and `readtable`/`writetable` in `stdlib/` (5 `io`
goldens, `io` suite now 22). The largest open areas are interactive GUI figure windows,
rich `.xlsx` formatting (only numeric single-sheet I/O is
supported), legacy `.xls`, and first-class `datetime` objects (currently
struct-based).
