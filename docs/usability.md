# Usability Ledger

Adytum is judged by whether an engineer can pick it up and use it for real
`.m` work, not only by the size of the feature list. This page records the
user-facing acceptance checks and the capabilities that go beyond the
reference product.

Run the automated gate:

```sh
bash scripts/usability_gate.sh   # exits 0 when every check passes
```

> **2026-12-30 independent review (supersedes the "ok" marks below)**: an
> 18-probe black-box review found behavior defects that this gate does not
> cover (wrong `eig`/`roots`/`sqrtm` values, complex reductions, `fft` shape,
> `table` dialect, `containers.Map` shadowing, missing functions, no text in
> PNG export, `?` for CJK in PDF, `imagesc` not a heatmap, `bench` measuring
> an internal capture path instead of `adytum run`). Verdict: **not yet usable
> as a drop-in runtime, not production-ready**. The tables below record what
> the scripted gate checked on the dates shown; they are not a claim of
> MATLAB behavior alignment. See `docs/acceptance.md` for the review record.

## 1. User acceptance checks (U1-U6)

| Area | Command | Verified on 2026-12-25 |
|---|---|---|
| U1 direct use from the shell | `adytum --version`, `adytum eval "disp(2+3)"`, `adytum script.m`, shebang `#!/usr/bin/env adytum` | ok (see `scripts/usability_gate.sh`) |
| U2 core language and math | classdef objects, matrix solve `x = A \ b`, struct-array indexed assignment | ok |
| U3 data and strings | `regexp('a1b22','[0-9]+','match')`, `class("abc") == "string"`, `table('A', [1;2])`, `readmatrix('a.xlsx')` | ok |
| U4 help, errors and plots | `help plot`, `adytum help disp`, `run` no spurious `ans = []`, `oracle run --suite plot` → 20/20 frozen SVG goldens | ok |
| U5 performance harness | `adytum bench --suite smoke --json` → 13/13; `--suite perf --json` → 13/13 (see §3; capture-path numbers, not user-path) | ok (capture path only) |
| U6 regression gate | `adytum oracle run --suite <name>` → 12 suites, 746/746 goldens | ok |

## 2. Beyond-the-reference capabilities

| # | Capability | Evidence | Status |
|---|---|---|---|
| 1 | Single binary, no runtime dependency | `otool -L target/release/adytum` → only `libiconv` and `libSystem` (system libraries) | yes |
| 2 | MIT license | `LICENSE`; `cargo deny check` (permissive allowlist in `deny.toml`) | yes |
| 3 | No license fee, no activation | MIT; the runtime does not phone home or read a license file | yes |
| 4 | Browser REPL via WASM | `scripts/build_wasm.sh` (release, 1.74 MB raw / 605 KB gzip); `scripts/wasm_smoke.sh` (headless Chromium) | yes |
| 5 | Embeddable C ABI | `include/adytum.h`, `libadytum` (cdylib/staticlib): eval/get/set/delete/list/clear/run_file, ABI version 2 | yes |
| 6 | Deterministic self-developed golden corpus | `scripts/golden_gate.py` → 746 goldens, 0 problems; `adytum oracle run` 746/746 | yes |
| 7 | Direct script invocation | `adytum file.m`, shebang line accepted by the lexer; `adytum run file.m` prints no spurious `ans =` | yes |
| 8 | Machine-readable reports | `bench --json`, `oracle run --json`, `parse --json` (`adytum.*/v1` schemas) | yes |
| 9 | Open, auditable provenance | public repository; `docs/provenance.md` + `scripts/cleanroom_check.sh` | yes |
| 10 | Cross-platform builds | workflow builds for Linux X64/ARM64, macOS ARM64/X64, Windows X64; release tarballs + `SHA256SUMS` (no tags/Releases) | yes |

## 3. Performance snapshot (Apple Silicon, 18 CPUs, release build)

> **Caveat (2026-12-30)**: the numbers in this section come from `bench`'s
> internal capture path (`eval_capture`), **not** from running a user script.
> For the same 1e7-iteration scalar loop, `adytum run script.m` takes about
> **4.0 s** wall clock (release build), while `perf.scalar_loop_1e7` reports
> ~7 ms. Treat the table as a regression baseline for the capture path only.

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
| `perf.for_loop_1e7` | ~4.8 ms |

Note (2026-12-29): after the array-tier and self-recursion JIT work,
`perf.fibonacci_recursive` is ~0.6 ms (was ~149 ms), `perf.vec_index_inc`
~75 ms and `perf.cell_struct` ~22 ms.
| `perf.fft_1024` | ~65 ms |
| `perf.csv_read_10mb` | ~19 ms |
| `perf.str_concat_1e5` | ~1.1 ms |

These are wall-clock numbers from one machine; treat them as a regression
baseline rather than a benchmark claim.

## 4. Known gaps

See `docs/compat.md` for the tested compatibility surface and
`docs/architecture.md` for crate boundaries. CSV/XLSX/JSON I/O is covered by
`readmatrix`/`writematrix`, `readtable`/`writetable`, `jsonencode/decode` and
`xlsxwrite/xlsxread` (io suite 49 goldens). Known gaps (documented in
`docs/compat.md`):

- interactive GUI figure window (1.x is headless; SVG/PNG/PDF export);
- rich `.xlsx` formatting and legacy `.xls` (numeric single-sheet only);
- `datetime`/`categorical` are struct-backed values whose `class()`/`isa()`
  report `datetime`/`categorical`; comparisons, `sort`, `TimeZone`,
  `tzoffset`, `Format` and `datestr` are supported;
- JIT covers scalar bodies, branches, while, for-range, `~`, `&`/`|`, unary
  `+` and scalar math builtins (`abs sqrt floor ceil min max round fix sign
  mod rem`, trig/exp/log family, `isnan isinf isfinite length numel`);
  array/vector-loop JIT stays on the VM;
- GPU is CPU simulation (`gpuArray`/`gather` identity, `gpuDeviceCount()` 0);
- `.p` files are identified and byte-disassembled, not decompiled.

## 5. U5 performance and resource baseline (2026-12-27)

`bench/usability_baseline.json` records five category baselines measured on
this machine (Apple M5 Max, 18 CPU, release build, 2026-12-27).
`bash scripts/usability_gate.sh` U5 runs `adytum bench --suite perf --json`,
prints each measured time against its limit (`baseline * 2.0`), and fails if
any category exceeds the limit or is missing:

| Category | Case | Baseline (ms) | Limit 2.0× (ms) |
|---|---|---|---|
| loop 1e7 | `perf.scalar_loop_1e7` | 7.483 | 15.0 |
| matmul 1000² | `perf.matmul_1000x1000` | 25.742 | 51.1 |
| FFT 1024 | `perf.fft_1024` | 64.826 | 129.7 |
| CSV 10 MB | `perf.csv_read_10mb` | 19.070 | 38.1 |
| string 1e5 | `perf.str_concat_1e5` | 1.138 | 2.3 |

`perf.csv_read_10mb` uses a self-generated 10.8 MB CSV fixture written by
the benchmark to `/tmp/adytum_bench_10mb.csv` (columns `123,464,789`,
900 000 rows) and reads its bytes with `fread`.

Maximum resident set size (`/usr/bin/time -l`, release build, 2026-12-27):

| Workload | Max RSS |
|---|---|
| `scalar_loop_1e7` | 2.8 MB (2 932 742 bytes) |
| `matmul_1000x1000` | 72.1 MB (75 612 160 bytes) |
| `csv_read_10mb` | 97.7 MB (102 465 742 bytes) |

## 6. Scale suite snapshot (MB-02, 2026-12-28)

`adytum bench --suite scale --json` (release, Apple M5 Max):

| Case | Time (ms) |
|---|---|
| `scale.matmul_2000` | ~162 |
| `scale.solve_1000` | ~501 |
| `scale.median_1e7` | ~16 |
| `scale.csv_read_100mb` | ~193 |
| `scale.vector_sum_1e7` | ~9 |
| `scale.json_1e5` | ~4 |

6/6 passed; `rss_mb` ≈ 1583 MB (dominated by the 100 MB CSV `fread` into a
double vector). `parfor` is sequential and `maxNumCompThreads()` returns 1 in
1.x (documented in `docs/compat.md`).
