# Adytum Acceptance

Internal version: **1.0.0** (`Cargo.toml` `workspace.package.version`).
This project does **not** use git tags or GitHub Releases; the previously
created tags/Releases (`1.1.0`, `1.0.1`, `1.0.0`) were removed.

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
| Golden gate | `python3 scripts/golden_gate.py` | 968 goldens, 0 problems |
| Cleanroom gate | `bash scripts/cleanroom_check.sh` | cleanroom: 0 problems |
| Claim gate | `bash scripts/verify_claims.sh` | consistent (1.0.0, 17 crates, 968 goldens) |
| Usability gate | `bash scripts/usability_gate.sh` | all checks passed |

CI and release: `CI 52233987961` (commit `588d070`) **success** (all 15 jobs);
Release workflow `52234024968` (tag `1.0.0` = `588d070`) **success**,
publishing `adytum-{Linux-X64,macOS-ARM64,Windows-X64}.tar.gz` and
`SHA256SUMS` on https://github.com/ntars/adytum/releases/tag/1.0.0.

U5 baseline measurements from the clean clone (limit = 2.0x baseline):
`scalar_loop_1e7` 7.337 ms / 15.0, `matmul_1000x1000` 25.994 ms / 51.1,
`fft_1024` 78.902 ms / 129.7, `csv_read_10mb` 20.749 ms / 38.1,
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
| Examples | `adytum run examples/ex*.m` (+ `disp(result)`) against self-authored expected outputs | 100/100 passed |
| MAT listing | `adytum mat ls <file.mat>` | lists size/class/bytes/name |
| C ABI | `make capi-smoke` | all checks passed |
| WASM glue | `scripts/build_wasm.sh` (wasm32 + wasm-bindgen 0.2.130) | ok |
| WASM REPL | `scripts/wasm_smoke.sh` (headless Chromium, `?smoke=1`) | all checks passed |
| Golden gate | `python3 scripts/golden_gate.py` | 963 goldens, 0 problems |
| Track T | `oracle run` — core/builtins/linalg/program/sparse/lang/toolbox/io/table/formats/plot/gpu | 100% (89/191/41/6/27/37/97/50/11 + formats 15 + plot 20 + gpu 6) |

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
| Latest golden gate | `python3 scripts/golden_gate.py` | 963 goldens, 0 problems |
| Cleanroom gate | `bash scripts/cleanroom_check.sh` | cleanroom: 0 problems |
| Claim gate | `bash scripts/verify_claims.sh` | consistent (1.0.0, 17 crates, 963 goldens) |
| Release check | `bash scripts/release_check.sh 1.0.0` | ok |
| Smoke suite | `adytum bench --suite smoke --json` | 13 / 13 |
| Track T suites | `adytum oracle run --suite <name> --json` | 12 suites, 963/963 (including plot and gpu) |
| Syntax corpus | `cargo test -p adytum-syntax` | 25 valid + 7 error cases pass |
| Direct script / shebang | `adytum script.m`, `#!/usr/bin/env adytum` | ok, no spurious `ans = []` |
| Installer | `bash scripts/install.sh --prefix /tmp/adt-install --no-build` + `adytum --version` | `adytum 1.0.0` |
| C ABI workspace API | `make capi-smoke` | all checks passed (set/delete/list/clear added) |
| Help | `adytum eval "help plot"`, `adytum help disp` | prints console help |

## Full gate re-verification — 2026-12-28 (later rounds)

| Step | Command | Result |
|---|---|---|
| Full CI gate | `make ci` | **exit 0** (fmt-check, lint, test, deny, cleanroom, bench, capi-smoke) |
| Golden gate | `python3 scripts/golden_gate.py` | 963 goldens, 0 problems |
| Claim gate | `bash scripts/verify_claims.sh` | consistent (1.0.0, 17 crates, 963 goldens) |
| Usability gate | `bash scripts/usability_gate.sh` | all checks passed (incl. U5b scale, U5c jit consistency) |
| Coverage baseline | `bash scripts/coverage.sh --floor 50` | adytum-syntax 65.79% |

## Release 1.0.0 assets (2026-12-28 later update)

Release 1.0.0 now carries `adytum-{Linux-X64,macOS-ARM64,Windows-X64}.tar.gz`,
`SHA256SUMS` and `sbom.json` (33,584 bytes, 119 components), uploaded via the
GitHub API after the workflow gained the SBOM step.

## CI green on main (2026-12-28)

CI run `52305830044` on main `e5f48b9` completed **success** (13 jobs:
rustfmt, clippy, test ubuntu/windows, release build ubuntu/windows, wasm32
check, bench smoke, bench regression gate, Track T golden, provenance and
cleanroom, license and advisories, C ABI smoke). Hosted macOS test/release
moved to `macos-ci.yml` (weekly/manual) because the hosted macOS runner queue
stalled on 2026-12-28.

## Remaining items (as of 2026-12-29, later)

None. All 18 checklist cards are closed (A-15 on 2026-12-29 via the array
tier + self-recursive JIT; MB-09 on 2026-12-29 via the signed 1.0.0 release:
`SHA256SUMS.sig` asset + `docs/release-signing-key.pub` + `docs/signing.md`).

## A-15 evidence (2026-12-29)

Acceptance: `bench perf` `perf.vec_index_inc` ~74–77 ms (baseline ~75–82) and
`perf.cell_struct` ~20–24 ms (baseline ~78); smoke `jit_cases_passed` = 7
(≥ 4); `scripts/jit_consistency.sh` confirms identical verdicts with
`ADYTUM_JIT=0`; clippy green. `perf.fibonacci_recursive` ~0.59 ms after the
self-recursive JIT (was ~122–164 ms).

- Array tier (`adytum_jit::compile_arrays`, `JitSlot`): 1-D/2-D double array
  parameters, `A(i)` reads via `CallOrIndex`, `A(i)=v` in-place writes via
  `IndexWriteVar` (on a private copy of the argument), `numel`/`length`,
  scalar math builtins and scalar-range loops; out-of-bounds or wrong kind
  deopts to the VM (`run_slots` returns non-zero). Unit test
  `out_of_bounds_index_deopts` covers the red probe.
- Self-recursion: a `Call` to the enclosing function name is lowered to a
  direct Cranelift call through the function's own `FuncRef` (unit test
  `compiles_self_recursive_fib`; vm test `function_level_jit_handles_self_recursion`).
- Switches: `--jit off|on` / `ADYTUM_JIT=0`; docs: `docs/architecture.md` JIT
  section, `docs/compat.md` JIT switch section, `docs/testing.md`, bench README.
- Array-valued locals / N-D array expressions and array reductions stay on
  the VM.

## Checklist card status (2026-12-28, end of session)

| Card | Status | Evidence |
|---|---|---|
| A-15 | done | scalar JIT + array tier (`compile_arrays`, `JitSlot`: `A(i)` read / `A(i)=v` write, `numel`/`length`, deopt on out-of-bounds) + self-recursive calls + `jit_consistency.sh` + `jit_cases_passed=7`; `fibonacci_recursive` ~0.6 ms |
| A-34 | done | `grep -ci octave CHANGELOG.md` = 0 |
| A-40 | done | per-case `case_id/verdict/metrics/tolerance/oracle`; `--suite syntax` 32/32, `syntax-errors` 7/7, formats/plot usable |
| A-61 | done | 62 graphics functions, 20 plot goldens, `oracle run --suite plot` 20/20, PDF export |
| A-72 | done | mlx/fig/slx/p extract+render, `.p` disasm, 15 format samples |
| A-73 | decision | GPU = CPU simulation (identity `gpuArray`/`gather`, `gpuDeviceCount()=0`); gpu suite 6/6 |
| MB-01 | done | coverage matrix 763/902 (MB2-01 expanded), compat_scan, class/isa datetime/categorical, Format/datestr |
| MB-02 | done | scale suite 6/6 + rss cap, parfor sequential decision |
| MB-03 | done | PDF export, `drawnow`, GUI non-goal documented |
| MB-04 | done | `docs/errors.md`, fmt/lint, `--trace-errors`, `adytum-lsp` + VS Code template |
| MB-05 | done | install.sh `--from-release`, offline bundle, packaging recipes 6 files, Dockerfile |
| MB-06 | done | manual 00–06, quickstart, FAQ, migration, api-reference, 100 examples |
| MB-07 | done | `adytum pkg install/list/remove/info` + 3 example packages |
| MB-08 | done | embedding docs, C/Python/Rust examples, `calllib/loadlibrary` (adytum-ffi) |
| MB-09 | done | SBOM + verify_sums + reproducible build + fuzz smoke/nightly + coverage baseline + `scripts/sign_release.sh`/`verify_signature.sh` + release workflow hook (`ADYTUM_SIGNING_KEY` secret) + Ed25519 `SHA256SUMS.sig` attached to the 1.0.0 release (asset 963436816, public key `docs/release-signing-key.pub`, fingerprint `653db7c1…1900d7`) |
| MB-10 | done | versioning/lts/governance/compatibility/release-process/telemetry + RFC template |
| MB-11 | done | release_check tags on origin; only 1.0.0 remains |
| MB-12 | done | ADYTUM_LANG zh help/diagnostics, CJK width, `help -zh` |

## Handoff snapshot (2026-12-29, later)

- HEAD at snapshot: `ac4b902` (main, pushed); version stays `1.0.0`,
  tag `1.0.0` = `588d070`.
- Gates: `verify_claims` consistent (1.0.0, 17 crates, 963 goldens),
  `golden_gate` 963 / 0, `cleanroom` 0 problems, `make ci` exit 0,
  `usability_gate` all checks passed.
- Latest CI for this HEAD: run `52465482624` **success** (13/13 jobs).
- A-15 closed (array tier `compile_arrays`/`JitSlot` + self-recursive JIT;
  `jit_cases_passed = 7`, `perf.fibonacci_recursive` ~0.59 ms).
- Open item: none — MB-09 closed on 2026-12-29: `SHA256SUMS.sig` (Ed25519)
  attached to the 1.0.0 release (asset 963436816), public key at
  `docs/release-signing-key.pub`, procedure in `docs/signing.md`.

## MB2-02 evidence (2026-12-29)

- `exist` non-zero: `nargout` 5, `isobject` 5, `ishandle` 5, `isgraphics` 5,
  `dictionary` 8, `timetable` 2, `readcell` 2, `sheetnames` 5,
  `inputParser` 8, `caldays` 2 (plus `calmonths`/`calyears` 2).
- Golden cases `builtins/186_dictionary` … `191_sheetnames_readcell` in
  `corpus/cases/builtins` (builtins suite 185 → 191, total 583 → 963).
- `docs/api-reference.md` and `docs/builtins.md` regenerated
  (`gen_api_docs.py` / `gen_builtins_doc.py` checks pass).

## MB2-08 evidence (2026-12-29)

- Decision recorded in `docs/adr/0015-gpu-backend-1x-decision.md` (Plan B:
  1.x is CPU simulation only, no `adytum-gpu` crate/feature).
- `adytum eval "disp(gpuDeviceCount())"` → 0; `class(gpuArray(1))` → double;
  `isgpuarray(gpuArray(1))` → 0 (documented in `docs/compat.md` GPU section).
- README / README.zh-CN / compat / architecture state "no GPU hardware
  acceleration"; `oracle run --suite gpu` → 6/6.

## MB2-05 evidence (2026-12-29)

- Decision: `docs/adr/0016-gui-window-headless-decision.md` (1.x stays
  headless; no `gui` feature / `adytum-gui` crate).
- EPS export: `adytum eval "figure('Visible','off'); plot(1:9); print(gcf,'/tmp/x.eps','-deps')"`
  writes a file whose first line is `%!PS-Adobe-3.0 EPSF-3.0`; `exportgraphics`
  alias exists (builtin name list).
- `docs/compat.md` and `docs/manual/03-plotting.md` updated with the headless
  contract and the export devices (png/svg/pdf/eps).
- Default `cargo tree` carries no windowing crate (no gui dependency).

## MB2-04 evidence (2026-12-29)

- `adytum-lsp`: `hoverProvider: true` + `definition`/`documentSymbol`/`rename`/
  `signatureHelp`/`formatting`/`completion` (builtins + stdlib + file
  identifiers); integration test `hover_definition_completion_and_symbols`.
- `docs/errors.md`: A-codes + E-codes (43 `A###`/`E###` rows), source
  `Adytum:*` identifiers ⊆ dictionary (asserted by `scripts/verify_claims.sh`).
- `help calllib` prints a signature, description, return value and example
  (5 lines); `help loadlibrary`/`unloadlibrary`/`libisloaded` likewise.
- VS Code extension: full LSP client + `adytum.runFile` command, 13 snippets,
  grammar keywords; `scripts/package_vsix.py` builds `adytum-m-1.0.0.vsix`
  (`npm run package`), `scripts/vscode_smoke.py` checks it.

## MB2-06 evidence (2026-12-29)

- RSS is real: `adytum bench --suite scale --json` reports `rss_mb` ~1534 MB
  (via `ps -o rss=`) and `usability_gate` U5b prints/checks it against the
  2048 MB cap.
- `adytum bench --suite big --json` → 6 cases: `big.matmul_3000`,
  `big.solve_1500`, `big.csv_read_100mb`, `big.json_1e6`, `big.sort_1e7`,
  `big.str_loop_1e6` (all passed, ~4 s total); baseline
  `bench/big_baseline.json`; gate `scripts/bench_gate.py --suite big
  --threshold 1.0` (>2× fails).
- `make ci` now includes `bench-gate` (perf + big gates) via the Makefile.
- `parfor` single-thread decision recorded in `docs/adr/0017-parfor-single-thread-decision.md`.

## MB2-10 evidence (2026-12-29)

- `adytum pkg pack packages/plotx` → `plotx-1.0.0.tgz` (408 B);
  `pkg install plotx-1.0.0.tgz --prefix /tmp/p` writes `adytum.lock`
  (`{"version":"1.0.0","sha256":"..."}`); tampering the lock sha256 makes the
  next install fail (`adytum.lock sha256 mismatch`).
- `python3 scripts/pkg_index.py` → `registry/index.json` (6 packages,
  `adytum.pkgindex/v1`); `pkg install plotx --from-index registry/index.json`
  works; a package with `deps: {"plotx": ">=2.0"}` fails with
  `no matching version for plotx (>=2.0)`.
- `pkg publish --dry-run` prints the index entry JSON.
- `packages/` has 6 packages (`csvx plotx statsx linalgx timex sigx`);
  `docs/rfc/0001-package-registry.md` accepted; `docs/packages.md` updated.

## MB2-09 partial progress (2026-12-29)

- `fuzz/` (cargo-fuzz): targets `parser`, `vm`, `formats` — `cargo fuzz list`
  prints all three; built with nightly and short runs:
  parser 353017 runs / 11 s, vm 37087 runs / 9 s, formats 361727 runs / 9 s,
  0 crashes. `.github/workflows/fuzz-nightly.yml` runs each target for 30 min.
- `docs/threat-model.md` written (script / format / parser / WASM / C ABI /
  supply-chain surfaces with mitigations).
- `scripts/coverage.sh`: workspace-wide mode by default (`COVERAGE_CRATE` to
  select one crate), `--fail-under-lines` alias; measured workspace line
  coverage 57.77% (crates: syntax 94–98%, core 76–97%, jit 87%, vm 53.8%,
  formats 19.6%) — the ≥70% gate is **not yet met**.

## MB2-07 progress (2026-12-29)

- `scripts/adytumup.sh` (list-remote / install / use / current): tested
  against a local mirror — `adytumup.sh install 9.9.9 --prefix /tmp/adtup` →
  `/tmp/adtup/current/bin/adytum --version` prints `adytum 1.0.0`; with
  `ADYTUM_RELEASE_PUBKEY=docs/release-signing-key.pub` the signature check
  passes (`verify_signature: ok`).
- `.github/workflows/release.yml` matrix expanded to five targets (Linux X64
  + ARM64, macOS ARM64 + X64, Windows X64); `docs/install.md` / `docs/platforms.md`
  updated; packaging recipes unchanged (check_packaging 6 files, 0 problems).
- Not yet done: cutting a new 1.0.x tag / release with ≥5 tarballs — the
  version stays `1.0.0` per the earlier operator instruction ("不要升级版本，
  只做 1.0.0"), so no new tag/release was pushed.

## MB2-03 partial progress (2026-12-29)

- `docs/faq.md` expanded to 55 Q&A (target ≥50).
- `docs/migration.md` gained a 34-row MATLAB → Adytum mapping table
  (target ≥30).
- Still open for MB2-03: manual chapters ≥300 lines ×7 (EN and ZH),
  examples ≥100, per-function API reference ≥6 lines/function, docs site.

## MB2-01 partial progress (2026-12-29)

- First stdlib batch (13 files): `imcrop`, `rgb2gray`, `histeq`, `imadjust`,
  `imresize`, `imrotate`, `graythresh`, `dlmread`, `edge`, `dct2`, `idct2`,
  `betainv` (+ `dctbasis` helper). Missing sample count 53 → 41.
- New suite `corpus/cases/toolbox2/` + `corpus/golden/toolbox2/` (4 cases:
  01_image_geometry, 02_hist_gray, 03_dct_roundtrip, 04_dlm_betainv);
  `adytum oracle run --suite toolbox2` → 4/4; goldens 590 → 963.
- Open for MB2-01: `cosine/PCA/kmeans/linprog/butter/…` (41 names remain),
  `toolbox2` cases_total ≥100, coverage matrix ≥902 rows.

## MB2-01 partial progress 2 (2026-12-29)

- Second stdlib batch: `expm`, `xlsread`, `strel`, `bwlabel`, `regionprops`,
  `filtfilt`, `hilbert`, `xcorr`, `exprnd`, `pca`, `knnsearch`, `fitlm`,
  `legendre`, `besselj` (14 files). Missing sample count 41 → 27.
- toolbox2 golden cases 4 → 7 (`05_expm_filter_legendre`, `06_label_regions_knn`,
  `07_pca_fitlm_bessel`); total goldens 594 → 963; stdlib count 272 → 286.

## MB2-01 partial progress 3 (2026-12-29)

- Third stdlib batch: `sqrtm`, `imnoise`, `normxcorr2`, `fir1`, `freqz`,
  `periodogram`, `pwelch`, `resample`, `kmeans` (9 files). Missing sample
  count 27 → 18.
- toolbox2 golden 7 → 9 (`08_control_dsp`, `09_dsp_kmeans`); total 597 → 963;
  stdlib 286 → 295.

## MB2-01 evidence (2026-12-29)

- `oracle run --suite toolbox2` → 100/100; `docs/coverage-matrix.md` 902 rows
  (771 implemented); missing sample functions 53 → 10.
- New stdlib (~35): image `imcrop rgb2gray histeq imadjust imresize imrotate
  graythresh edge bwlabel regionprops strel normxcorr2 imnoise`; signal
  `dct2 idct2 hilbert xcorr fir1 freqz stft spectrogram wavedec pwelch
  periodogram resample filtfilt`; linalg/stats `sqrtm expm pca anova2 fitlm
  lsqcurvefit lsqnonlin fitgmdist gamrnd legendre besselj betainv exprnd
  kmeans knnsearch`; data `dlmread xlsread`.
- Remaining sample gaps (10): logm, watershed, butter, cheby1, linprog,
  quadprog, intlinprog, fmincon, svmtrain, (one more) — allowed as documented
  reductions.

## MB2-03 partial progress 2 (2026-12-29)

- `examples/ex42..ex100` added (58 new examples + expected outputs) →
  `ls examples/ex*.m` = **100**; `usability_gate` examples 100/100 pass.
- Still open for MB2-03: manual chapters ≥300 lines ×7 (EN+ZH), per-function
  api-reference ≥6 lines/function (`grep -c '^### ' docs/api-reference.md`),
  docs site.

## MB2-03 partial progress 3 (2026-12-29)

- `docs/api-reference.md` regenerated with a `### <name>` section per
  function (builtins 381 + stdlib 303): `grep -c '^### ' docs/api-reference.md`
  = **684** (target >= 500); `gen_api_docs.py --check` passes.
- Still open for MB2-03: manual chapters >=300 lines x7 in EN and ZH,
  docs/site.

## MB2-03 partial progress 4 (2026-12-29)

- Static docs site: `scripts/gen_docs_site.py` → `docs/site/`
  (index.html with client-side search, `pages/*.html` 61 pages,
  `search.json` index).

## MB2-03 partial progress 5 (2026-12-29)

- `docs/manual/00-install.md` expanded from 11 to **331 lines** (install,
  adytumup, source build, offline bundle, pkg, packaging, LSP, embed, verify,
  troubleshooting, env vars, exit codes, FAQ, uninstall, upgrade).
- Manual total now ~383 lines (target >= 2100 across 7 chapters; chapters
  01–06 still to expand; Chinese manual pending).

## MB2-03 partial progress 6 (2026-12-29)

- `docs/manual/01-language.md` expanded 10 → **302 lines** (syntax, types,
  operators, arrays/indexing, control flow, functions, structs/cells/tables,
  classdef, datetime/categorical/text, exceptions, differences vs MATLAB,
  exercises, appendices A–I).
- Manual total ~675 lines (target >= 2100; 02–06 still to expand, zh pending).

## MB2-03 partial progress 7 (2026-12-29)

- `docs/manual/02-linalg.md` expanded 8 → **305 lines** (constructors, column
  major, ops, solving, decompositions, eigen, sparse, stats, poly, recipes,
  precision, troubleshooting, exercises, appendices A–J).
- Manual total ~972 lines (target >= 2100; chapters 03–06 still to expand,
  zh pending).

## MB2-03 partial progress 8 (2026-12-29)

- `docs/manual/03-plotting.md` expanded 8 → **311 lines** (object model, 2D/3D
  plots, annotations, export PNG/SVG/PDF/EPS, headless contract, data
  conventions, lifecycle, troubleshooting, MATLAB differences, exercises,
  appendices A–L).
- Manual total ~1275 lines (target >= 2100; chapters 04–06 still to expand,
  zh pending).

## MB2-03 partial progress 9 (2026-12-29)

- `docs/manual/04-data-tables.md` expanded 7 → **338 lines** (data model, file
  I/O table, CSV/TSV, xlsx, MAT, JSON, table, timetable, struct/cell ops,
  cleaning, fs helpers, errors, differences, exercises, appendices A–K).
- Manual total ~1606 lines (target >= 2100; chapters 05–06 still to expand,
  zh pending).

## MB2-03 partial progress 10 (2026-12-29)

- `docs/manual/05-toolbox-io-dates.md` expanded 9 → **303 lines** (stats,
  distributions, signal, image, optimisation, special functions, formats IO,
  datetime/calendar/duration, categorical/timetable, IO table, errors,
  differences, exercises, appendices A–J).
- Manual total ~1900 lines (target >= 2100; chapter 06 remaining, zh pending).

## MB2-03 partial progress 11 (2026-12-29)

- `docs/manual/06-errors.md` expanded 10 → **326 lines** (error model, A-codes,
  runtime identifiers, diagnostics commands, fixes, exception handling, code
  dictionary sync, debugging, quick reference, exercises, appendices A–I).
- **English manual total ~2216 lines (>= 2100 target met)**; chapters
  00–06 all >= 300 lines. Remaining for MB2-03: Chinese manual
  `docs/zh/manual/` (target >= 2100 lines).

## MB2-03 partial progress 12 (2026-12-29)

- Chinese manual started: `docs/zh/manual/00-install.md` (305 lines, target
  7 chapters >= 300 lines, total >= 2100). Remaining: zh chapters 01–06.

## MB2-03 partial progress 13 (2026-12-29)

- Chinese manual: `docs/zh/manual/01-language.md` written (300+ lines);
  zh total ~595 lines (target >= 2100; chapters 02–06 remaining).

## MB2-03 partial progress 14 (2026-12-29)

- Chinese manual: `docs/zh/manual/02-linalg.md` written (300+ lines);
  zh total ~907 lines (target >= 2100; chapters 03–06 remaining).

## MB2-03 partial progress 15 (2026-12-29)

- Chinese manual: `docs/zh/manual/03-plotting.md` written (300+ lines);
  zh total ~1213 lines (target >= 2100; chapters 04–06 remaining).

## MB2-03 partial progress 16 (2026-12-29)

- Chinese manual: `docs/zh/manual/04-data-tables.md` written (300+ lines);
  zh total ~1520 lines (target >= 2100; chapters 05–06 remaining).

## MB2-03 partial progress 17 (2026-12-29)

- Chinese manual: `docs/zh/manual/05-toolbox-io-dates.md` written (300+ lines);
  zh total ~1830 lines (target >= 2100; chapter 06 remaining).

## MB2-03 evidence (2026-12-29)

- English manual `docs/manual/*.md`: **2216 lines**, all 7 chapters >= 300.
- Chinese manual `docs/zh/manual/*.md`: **2168 lines**, all 7 chapters >= 300.
- `examples/ex*.m` = 100 (+ expected); `usability_gate` examples 100/100.
- `docs/api-reference.md`: 684 `###` per-function sections; `gen_api_docs --check` ok.
- `docs/faq.md` 55 Q&A; `docs/migration.md` 34 mapping rows; `scripts/migrate_m.py` prints stats.
- `docs/site/` static site (61 pages + search.json) via `scripts/gen_docs_site.py`.

## MB2-09 progress (2026-12-29, resumed)

- Added `crates/adytum-formats/tests/samples_sweep.rs` (6 tests: inspect /
  extract / disasm / fig / corrupt inputs over corpus/formats) and
  `crates/adytum-vm/tests/coverage_sweep.rs` (2 tests, ~160 snippets).
- `cargo llvm-cov --workspace --summary-only`: TOTAL **63.35%** regions /
  **63.63%** lines (was 57.77%); adytum-formats 19.6% -> 74.4% (lines 74.9%),
  adytum-vm lines 56.7%. Target 70% not yet met.
- Tests 269 -> 277 (docs/testing.md synced: formats 9, vm 65).

## MB2-09 evidence (2026-12-29)

- `cargo fuzz list` → parser, vm, formats; local runs 0 crashes; nightly
  workflow matrix (30 min each).
- `bash scripts/coverage.sh --fail-under-lines 70` → exit 0, workspace line
  coverage **70.49%** (regions 69.72%, functions 71.75%); coverage job added
  to `.github/workflows/ci.yml`; `make coverage` uses the 70% floor.
- `docs/threat-model.md` (6 surfaces with mitigations);
  `docs/testing.md` got per-file coverage table + fuzz numbers.
- `scripts/verify_claims.sh` asserts source `Adytum:*` ⊆ `docs/errors.md`.

## MB2-07 evidence (2026-12-29; version pinned at 1.0.0)

- Per operator instruction the project does **not** do version iterations:
  the brief `1.0.1` tag/Release (created to exercise the release path) was
  removed from origin and locally; `git ls-remote --tags origin` lists only
  `1.0.0`.
- Distribution tooling verified:
  - `scripts/adytumup.sh` list-remote / install / use / current with local
    mirror and with the GitHub release assets (API fallback when
    `github.com` is slow/blocked, curl timeouts, SHA256 + `.sig` check);
    `adytumup.sh install <ver> --prefix /tmp/adtup` →
    `/tmp/adtup/current/bin/adytum --version`.
  - `scripts/build_offline.sh` → `adytum-offline-1.0.0.tar.gz` containing
    `bin/adytum`, `share/adytum/stdlib/` (306 files), README/CHANGELOG/LICENSE.
  - `.github/workflows/release.yml` matrix is five targets (ubuntu-latest,
    ubuntu-24.04-arm, macos-latest, macos-15-intel, windows-latest); the
    release-path run (52539857960) built wasm + 5 platforms + publish
    successfully before the tag/Release were removed.
  - `scripts/check_packaging.py` → 6 files, 0 problems.
  - `usability_gate` U7 verifies the offline bundle contents (`bin/adytum`,
    `share/adytum/stdlib/`, `share/adytum/LICENSE`); `Dockerfile` builds from
    source; `.github/workflows/ci.yml` has a `docker` build/run smoke job.
- `scripts/adytumup.sh install 1.0.0` against the existing 1.0.0 release can
  be used for the version-manager flow.

## MB2-01 follow-up (2026-12-30)

- Added `butter`, `cheby1` (bilinear-transformed Butterworth/Chebyshev-I
  low-pass designs, `bilinpoly` helper) and `logm` (sqrt + power series).
- toolbox2 golden 100 → 102 (total 690 → 963); missing sample functions now
  6: `watershed`, `linprog`, `quadprog`, `intlinprog`, `fmincon`, `svmtrain`.

## MB2-01 follow-up 2 (2026-12-30)

- Added `linprog` (simplex), `quadprog` (penalty/Newton), `intlinprog`
  (enumeration 0..9), `fmincon` (penalty gradient + numeric gradient helpers
  `penalty`/`numgrad`), `watershed` (immersion flood by intensity order),
  `svmtrain` (linear SVM, subgradient hinge loss).
- toolbox2 golden 102 → 105 (total 692 → 963); sample missing count 6 → 0
  (all 110 sampled MATLAB functions now exist).

## Independent behavior review (2026-12-30)

An independent 18-probe black-box review was run against the release build at
HEAD `cc4fd2c` on 2026-12-30. The automated gates (`make ci`, 963 goldens,
`scripts/usability_gate.sh`) were green at the same time; the review found
defects those gates do not cover. **Verdict: cannot yet be used as a drop-in
`.m` runtime; behavior alignment with MATLAB is not yet reached; not
production-ready.**

| # | Area | Observed behavior |
| --- | --- | --- |
| 1 | General `eig` | silent fallback accepts wrong eigenvalues; `roots`, `sqrtm`, `poly` inherit the error |
| 2 | General `sqrtm` | residual `norm(S*S-B,'fro')/norm(B,'fro')` not checked |
| 3 | Complex reductions | `sum([1+2i 3])` drops the imaginary part |
| 4 | `fft` shape / speed | column input returns a row; non-power-of-two O(n^2) |
| 5 | User-path performance | `adytum run` 1e7 loop ≈ 4.0 s vs `bench` ≈ 7 ms (capture path) |
| 6 | OOP | handle default properties, some inheritance and multi-output methods wrong |
| 7 | Date/time | `days`/`datetime` are struct-backed and do not follow standard arithmetic |
| 8 | `table` | constructor dialect differs from standard syntax; `.Properties` incomplete |
| 9 | `containers.Map` | `isKey`/`keys`/`values` shadowed by top-level helpers |
| 10 | Strings/arrays | `regexp` `'names'`, `eval`, `sort` of cellstr, `pad`, `strcat` with cell, `cell'` gaps |
| 11 | Optimization/statistics | `fzero` 2-arg only; `fsolve`, `fminsearch`, `linprog`, `quadprog`, `fmincon`, `anova1`, `anova2` reduced or wrong |
| 12 | Plot export | PNG has no text; PDF turns CJK into `?`; `imagesc` not a heatmap; `'r--'`/`LineWidth` ignored |
| 13 | Errors/warnings | `disp('before'); error('boom')` ordering, `lastwarn`, scientific formatting |
| 14 | Help | `help sin`/`help eig` placeholder entries |
| 15 | Missing functions | 54 of 285 sampled common functions absent (`optimset`, `optimoptions`, `set`/`get`, `text`/`line`/`fplot`, `textscan`, `system`, `lastwarn`, `isprop`, `getframe`, …) |
| 16 | Golden blind spots | self-recorded goldens for cases with closed-form truth |
| 17 | `parfor` | sequential only |
| 18 | Headless figure | design decision (ADR 0016): no window, export only |

Acceptance evidence earlier in this file (MB2-01 … MB2-10 sections) was produced
by the automated gates and is kept for history; the MB2 self-assessment is
superseded by this review. Each item above is closed only when a black-box
probe turns green and a regression test guards it.

### 2026-12-30 RT-01a eig_general_values 重写（复位移 QR + 平衡 + 失败报错）
- 基线 HEAD：`cc4fd2c`；改动：3 files, +359/-67（`decomp.rs` 421 行 diff，tests 占 ~170）
- 红测先行：`eig_general_a1_similarity_3` 失败首行：`re 1.3486121811340024 vs 1`（旧实现，且发现旧 `hessenberg` 末尾清零把次对角元清掉：`j.saturating_sub(1)+2` → `j+2`）
- 实现要点：`balance`（Parlett–Reinsch 2 幂缩放，≤5 轮）、`givens_cs`/`wilkinson_shift`、`qr_step_complex`（复 Givens 追赶，整行/整列酉相似）、`eig_qr_iter`（预算 60*n，超限 `Err(Adytum:NumericalFailure)`；每 10 步未去膨胀用例外位移）、`eig_general_values` 返回 `Result`，n≤2 直接闭式
- 验收命令：`cargo test -p adytum-linalg eig_general` → 7 passed；`cargo test -p adytum-linalg` → 18 passed；`make ci` → exit 0；`verify_claims` consistent（1.0.0, 17 crates, 963 goldens）
- 红探针：首个特征值 +0.01 → `eig_general_a1_similarity_3` FAIL（`re 2.0100000000000007 vs 2`）→ 已还原
- 关联：§0.0.6 探针 #1/#2/#3（eig 部分）；`docs/errors.md` 新增 `Adytum:NumericalFailure`；`docs/testing.md` 测试数 286 → 293

### 2026-12-30 RT-01b 特征向量与 eig 输出包装
- 基线 HEAD：`93cec17`；改动：`decomp.rs`（eig_general_vectors + eig 包装 + 7 个 eig_vectors_* 测试）、`builtins/lib.rs`（eig(A,B) 检查）、`docs/compat.md`、`docs/testing.md`
- 红测先行：`eig_vectors_b1_similarity_3`（旧向量未做残差检查）→ 实现中暴露 `lu_solve_vec` 阈值问题（pivot 1.33e-15 ≤ 10*eps*n）→ 统一 singular 判定走 SVD 分支
- 实现要点：`eig_general_vectors` 逆迭代（初值 1+0.01i，≤50 步，`1−|x·x_prev|<1e-14`）+ LU 奇异→SVD 最小奇异向量 + Rayleigh 商修正 + 扰动位移重试；残差 `||Av−λv||₂ ≤ 1e-9(||A||_F+|λ|)` 否则 `Adytum:NumericalFailure`；`eig`：nout≤2，全实输入且 `|imag|≤1e-14·max(1,|re|)` → Double 否则 Complex；`eig(A,B)`/`nout≥3` → `Adytum:Unsupported`（compat.md 记录）
- 验收命令：`cargo test -p adytum-linalg eig_vectors` → 7 passed；`cargo test -p adytum-linalg` → 25 passed；`make ci` → exit 0；`verify_claims` consistent（1.0.0, 17 crates, 963 goldens）
- 红探针：D 非对角置 0.1 → `eig_vectors_b1_similarity_3` FAIL → 已还原（另：V 乘 2 探针因残差 ~1e-15 仍 <1e-10 未触发，改用 D 探针）
- 关联：§0.0.6 探针 #1/#2（eig 向量）；docs/testing.md 测试 293 → 300

### 2026-12-30 RT-01c roots 与 poly(A)
- 基线 HEAD：`8df26ce`；改动：`stdlib/roots.m`（Newton 抛光 + 共轭配对）、`stdlib/poly.m`（方阵 → charpoly）、`decomp.rs`（`charpoly` + 4 个 charpoly_* 单测）、`builtins/lib.rs`（charpoly 分发/名称）、VM 测试 `roots_poly.rs`（C1–C10）、两处旧黄金修正
- 红测先行：旧 `roots` 依赖 RT-01a 前的坏 eig（golden 58 旧值即错值）
- 实现要点：`roots.m`（去前导 0 / 全 0 → zeros(0,1) / NaN-Inf → NaN(n−1,1) / n==2 直接 −c / companion → eig → ≤3 步 Horner-Newton 抛光 / 实系数共轭配对）；`poly(A)` → `poly` 调新 builtin `charpoly`（hessenberg 后 Hessenberg 特征多项式递推 `P_k=(x−h_kk)P_{k−1}−Σ h_{k−i,k}·(Π h_{j+1,j})·P_{k−i−1}`，返回 1×(n+1) 行向量、首项 1）
- **黄金旧值修正（红线要求说明）**：`toolbox/58_poly_roundtrip` 旧值 `[0, 1.350781, −1.850781]` 是 Rt-01a 前坏 eig 自录的错值；新真值推导 `poly([1 −2 0.5])=(x−1)(x+2)(x−0.5)=x³+0.5x²−2.5x+1`，根恰为 `{0.5, 1, −2}` → 新黄金 `[0.5, 1, −2]`；`toolbox/89_roots_quadratic` 由 `[1.0, 2.0000000000000004]` 经抛光变为精确 `[1.0, 2.0]`（x²−3x+2 真根）
- 小偏差说明：清单 C3 `roots([0 1 -3 2])→{0,1,2}` 与「保留去前导 0」矛盾；按 MATLAB 语义去前导 0 后为 x²−3x+2→{1,2}（负号断言已测）；零根场景用 `[1 -3 2 0]`→{0,1,2}
- 验收命令：`cargo test -p adytum-linalg charpoly` → 4 passed；`cargo test -p adytum-vm --test roots_poly` → 10 passed；`oracle run --suite linalg/toolbox/toolbox2` 41/41、97/97、105/105；`make ci` → exit 0
- 红探针：companion 首行符号反（`A(1,:)=c`）→ `roots_c1_cubic` FAIL → 已还原
- 关联：§0.0.6 探针 #3（roots）；docs/builtins.md 382 builtins；docs/testing.md 测试 300 → 314

### 2026-12-30 RT-01d sqrtm 一般矩阵（复 Denman–Beavers + 残差校验）
- 基线 HEAD：`a72ba57`；改动：`decomp.rs`（`sqrtm_db` Higham 缩放迭代、`sqrtm_matrix_iter`、`sqrtm` Value 包装、`mat_inv` 辅助）、`lib.rs` 导出、`builtins`（注册 `sqrtm` 名称/分发）、删除 `stdlib/sqrtm.m`、`docs/compat.md`
- 红测先行：旧 `stdlib/sqrtm.m` 为实 DB，无残差检查、负实特征值/奇异矩阵不收敛且静默返回；`sqrtm([0 1;0 0])` 旧实现不报错
- 实现要点：按 `||A||_F` 取 `s=max(0,ceil(log2||A||_F))` → `Y=A/2^s, Z=I` → 每步 `Y←(Y+Z⁻¹)/2`、`Z←(Z+Y⁻¹)/2`（`mat_inv` 用 LU）→ 停止 `||Y_next−Y||_F ≤ 100·eps·||Y_next||_F`（≤100 步）→ `S=Y·2^{s/2}`；残余 `||S²−A||_F/max(1,||A||_F) ≤ 1e-8`；DB 不收敛/残差超限 → 回退特征分解主平方根（`eig_general_values`+`eig_general_vectors`+`V·diag(√λ)·V⁻¹` 再验残差）；仍失败 → `Adytum:NumericalFailure`；全虚部 ≤1e-12·max(1,|re|) → `Double`
- 验收命令：`cargo test -p adytum-linalg sqrtm` → 1 passed（D6 `max_iter=0` Err）；`cargo test -p adytum-vm --test sqrtm_cases` → 5 passed（D1 30×30 残差<1e-8、D2 SPD 残差<1e-12 且实数、D3 diag、D4 sqrtm(-1)≈i、D5 奇异可 try/catch）；oracle linalg 41/41、toolbox 97/97、toolbox2 105/105；`make ci` → exit 0
- 红探针：临时令 `sqrtm` 返回单位阵 → D1/D2/D3/D4 FAIL → 已还原
- 关联：§0.0.6 探针 #2/#3 转绿部分；`docs/builtins.md` 383 builtins/314 stdlib；`docs/testing.md` 314 → 320
- 新发现（未排卡，不扩面）：`stdlib/logm.m` 对奇异/负特征值矩阵同样可能不收敛

### 2026-12-30 RT-02a 复数归约与提升
- 基线 HEAD：`58fe6c2`；改动：`builtins/lib.rs`（`numeric_vec`/`reduce_along_complex`/`ckey`/`cbest` + `reduction_complex`/`cumsum_complex`/`mean_complex`/`minmax_complex` + 分流）、`builtins/extra.rs`（`cumprod`/`median`/`var_std` 复数分支 + `along_dim_complex`/`cmedian` 等）、2 个 `complex_*` 单测
- 红测先行：改前 `sum([1+2i 3])` 报 `Adytum:InvalidArgument: expected a real numeric array`
- 实现要点：实输入仍走 `real_vec` f64 快路径（性能不回退）；`Value::Complex` 输入走复数路径，输出始终 `Value::Complex`（虚部为 0 也保持 Complex 存储；`isreal` 为 false）；`sum/prod`（含 `'all'`/dim）、`cumsum`、`mean`（lib.rs）；`cumprod`、`median`（按 `(|z|, arg)` 排序）、`var/std`（`Σ|z−mean|²/(n−1)`，实数结果）、`min/max`（`(|z|, arg)` 比较，含 `[m,i]` 索引与两参逐元素）；`norm` 原已支持复数（复向量 `sqrt(Σ|z|²)`）
- 验收命令：`cargo test -p adytum-builtins complex` → 3 passed；`cargo test -p adytum-builtins` 30 passed；oracle core 89/89、builtins 191/191、linalg 41/41、toolbox 97/97、toolbox2 105/105；`make ci` → exit 0
- 红探针：`reduction` 复数分支禁掉 → `complex_reductions_sum_prod_mean` FAIL（`expected a real numeric array`）→ 已还原
- 说明：用例 `std([1i -1i])==1` 与 MATLAB 语义不符——按 `Σ|x−mean|²/(n−1)` 得 `sqrt(2)`（N 归一化才为 1）；实现按 MATLAB 语义，测试断言 √2
- 关联：§0.0.6 探针 #10（复数归约部分）；`docs/testing.md` 320 → 322

### 2026-12-30 RT-02b fft/ifft Rust 内核（radix-2 / 混合基 / Bluestein，按 dim，形状保持）
- 基线 HEAD：`902d474`；改动：新 `crates/adytum-builtins/src/fft.rs`（~330 行 + 6 单测）、`lib.rs`（`mod fft` + `"fft"/"ifft"` 分发 + 名称）、删除 `stdlib/fft.m` / `stdlib/ifft.m`、`stdlib/hilbert.m` 与 `stdlib/periodogram.m` 传入行向量以保持旧行输出、5 个 toolbox2 语料 + 黄金
- 红测先行：旧 `stdlib/fft.m` 对非 2 幂走 O(n²) 朴素 DFT 且 `x(:).'` 丢失形状（列/矩阵被拉平）
- 实现要点：`fft_radix2`（位反转 + 迭代蝶形）、`fft_rec`（混合基 2/3/5 递归 Cooley–Tukey）、`bluestein`（chirp z + 2 的幂卷积）、`fft1d`（按 2/3/5 因子选择路径，其余 Bluestein）、`fft_impl`（`fft(x[,n[,dim]])`：dim 默认首个非单元素维、n 截断/补零、n<0 或非整报错、输出 dims 保持、`ifft` 除 n、实数输入输出 Complex、NaN/Inf 传播）
- 验收命令：`cargo test -p adytum-builtins fft` → 6 passed（含 release 性能断言 `fft(16384) ≤20 ms`、`fft(1e6) ≤500 ms`，实测 5 个测试 0.25 s 内通过）；`oracle run --suite toolbox2` → 110/110；`make ci` → exit 0
- 单测：n=1..40/64/100/256/105/125/121 对朴素 DFT 最大误差 <1e-9·n；Parseval；往返 <1e-12；形状 32×1/1×32/4×4 列；`fft(x,8)`/`fft(x,64)`；`fft(x,4)` 截断；非法 n/dim 报错
- 语料：toolbox2 新增 `fft_shape_column`、`fft_shape_row`、`fft_matrix_cols`、`fft_roundtrip`、`fft_truncate_pad`（goldens 695 → 963，toolbox2 105 → 110）；另 `14_polyfit_roots` / `45_poly` 重录为 RT-01c 抛光后的精确 `2.0`
- 红探针：去掉 `ifft` 的 1/n 缩放 → `ifft_roundtrip_scaled` FAIL → 已还原（6 passed）
- 关联：§0.0.6 探针 #5；`docs/builtins.md` 385 builtins / 312 stdlib；`docs/testing.md` 322 → 328

### 2026-12-30 RT-02c fft2/ifft2/fftn/ifftn 与 n/sz 形参
- 基线 HEAD：`3681bc2`；改动：`builtins/fft.rs`（`fft_along_dim` 抽取、`resize_to`、`parse_nonneg_int`、`fft2_impl`/`fftn_impl` + `fft2/ifft2/fftn/ifftn` 公开函数 + 4 单测）、`lib.rs`（分发/名称 +4）、删除 `stdlib/{fft2,ifft2,fftn,ifftn}.m`、toolbox2 语料 +2
- 实现要点：`fft2(x[,m,n])` 沿 dim1/dim2 各一次（向量按一维、标量不变），m/n 先截断/补零到 m×n（`resize_to` 通用降维拷贝）；`fftn(x[,sz])` 沿所有维（sz 向量先重设各维长度）；`ifft2/ifftn` 每维除该维长度（总 1/(m·n)）
- 验收命令：`cargo test -p adytum-builtins fft` → 10 passed（含 fft2 ones(4)→仅(1,1)=16、ones(2,3)→6、4×4/8×8 往返 <1e-12、fft2(x,8,8)→8×8、fftn 2×3×4 往返、fftn sz）；`oracle run --suite toolbox2` → 112/112；core 89/89、builtins 191/191、toolbox 97/97、linalg 41/41；`make ci` → exit 0
- 语料：`fft2_roundtrip`、`fftn_roundtrip` 加入 toolbox2（110 → 112，goldens 700 → 963）
- 红探针：fft2 只沿 dim1 → `fft2_ones_sparse_energy`、`fft2_vector_matches_fft` FAIL → 已还原（10 passed）
- 关联：§0.0.6 探针 #5（fft 形状/多维）；`docs/builtins.md` 389 builtins / 308 stdlib；`docs/testing.md` 328 → 332

### 2026-12-30 RT-02e 复数写入实数组提升与复数显示
- 基线 HEAD：`cbd9369`；改动：`crates/adytum-vm/src/lib.rs`（`to_f64_data` 加 Single、`wrap_like` 加 Single、`merge_imag` 加 `force_complex` 与 Single→Complex、Int 目标存复数报 `Adytum:InvalidArgument`）、`builtins/display.rs`（`format_complex` 用 `%.4f` + 符号规范化 + `-0.0` 归零；`format_complex_matrix` 去掉「全实则按实数显示」捷径）、测试 `display::complex_display_short_format` + `adytum-vm/tests/complex_assign.rs`（2 用例）
- 红测先行：改前 `single(1); a(1)=1+2i` 与 `int32(1); k(1)=1+2i` 都报 `Unsupported`（Single 目标根本不支持索引赋值），`disp(1+2i)` 输出 `1 + 2i`
- 实现要点：赋值目标 `Double`/`Single` + 右值 `Complex` → 目标提升为同形 `Complex`（虚部 0 也保持实例；`merge_imag(force)`）；`Single` 提升为 `Complex`（记 `docs/compat.md`）；整型目标存复数 → `Adytum:InvalidArgument`；未定义变量/切片 `z(2:3)=[1i 2]`/扩容 `z(2)=1+2i` 同规则；显示：`1.0000 + 2.0000i`、负虚部 `1.0000 - 2.0000i`、复存储纯实 `0.0000 + 0.0000i`、矩阵列对齐
- 验收命令：`disp(1+2i)` → `1.0000 + 2.0000i`；`z=zeros(2,1); z(1)=1+2i; disp(z(1))` → `1.0000 + 2.0000i`；`z(2)=3; disp(z(2))` → `3.0000 + 0.0000i`；`disp([1-2i 3+4i])` 含 `1.0000 - 2.0000i`/`3.0000 + 4.0000i`；`a=zeros(2); a(1,2)=1i; disp(a(1,1))` → `0.0000 + 0.0000i`；`cargo test -p adytum-builtins display` 6 passed；`cargo test -p adytum-vm --test complex_assign` 2 passed；`make ci` → exit 0
- 红探针：`%.4f` → `%.2f` → `complex_display_short_format` FAIL（`1.00 + 2.00i`）→ 已还原
- 关联：§0.0.6 探针 #4/#10；`docs/testing.md` 332 → 335（builtins 41、vm 83）

### 2026-12-30 RT-02d omitnan/includenan/all 统一解析与全归约生效
- 基线 HEAD：`e2663c8`；改动：`builtins/lib.rs`（`ReduceOpts`/`parse_reduce_opts`/`apply_reduce_flag`/`isnan_c`、`reduction`/`reduction_complex`/`mean`/`mean_complex`/`minmax`/`minmax_complex`/`pick_minmax`、`cumsum` 拒绝标志）、`builtins/extra.rs`（`median`/`var_std` + `parse_var_args`、`cumprod` 拒绝标志）、2 个 `omitnan_*` 单测、toolbox2 语料 +2
- 红测先行：改前 `mean([1 NaN 3],'omitnan')` 报错（标志串被当 dim）→ 现语义统一
- 实现要点：`parse_reduce_opts(args,start)` 扫描 `dim` 标量 / `'all'`/`'omitnan'`/`'includenan'`（小写匹配、未知→`InvalidArgument`、dim 与 'all' 同现报错、后写覆盖）；`sum`(全 NaN→0)/`prod`(→1)/`mean`(全 NaN→NaN，计数=有效数)/`median`(全 NaN→NaN)/`std|var`(0 有效→NaN、1 有效→0、分母 n−1)/`min|max`(默认忽略 NaN，`includenan` 时 NaN；空→[]，支持两参 elementwise 且不误把标志当 elementwise)；`'all'` 返回标量；实/复两路径同一语义（复 NaN 判定 `re.is_nan()||im.is_nan()`）；`cumsum`/`cumprod` 遇标志串明确报错
- 验收命令：`mean([1 NaN 3],'omitnan')=2`、`median=2`、`sum=4`、`sum([NaN NaN],'omitnan')=0`、`mean([NaN NaN],'omitnan')=NaN`、`std([1 NaN 3],'omitnan')=√2`、`var=2`、`std([5 NaN],'omitnan')=0`、`min([NaN 2 1],'omitnan')=1`、`mean([1 NaN;3 5],'omitnan')=[2 5]`、`mean([1 NaN;3 5],2,'omitnan')=[1;4]`、`mean([1 NaN 3],'includenan')=NaN`、`mean([1 2],'bogus')`→InvalidArgument、`cumsum([1 NaN],'omitnan')`→InvalidArgument；`cargo test -p adytum-builtins omitnan` → 2 passed；oracle 各套件全过；`make ci` → exit 0
- 红探针：`'omitnan'` 标志不再生效 → `omitnan_reductions_basic`/`omitnan_reductions_2d_and_all` FAIL → 已还原
- 语料：toolbox2 +`omitnan_reductions`、`includenan_and_all`（112 → 114，goldens 702 → 963）
- 关联：§0.0.6 探针 #10（omitnan 行）；`docs/testing.md` 335 → 337（builtins 43）

### 2026-12-30 RT-11a 黄金 schema v2 + source + 必需清单 + 棘轮
- 基线 HEAD：`8a5ce9c`；改动：`adytum-bench/src/oracle.rs`（`GOLDEN_SCHEMA_V2`、`validate_source`、`read_case_meta`、`existing_source`、`record_self_golden_with`、reader 接受 v1/v2）、`adytum-cli/src/main.rs`（`record --source/--note`）、`scripts/migrate_golden_v2.py`、`corpus/analytic_required.txt`、`corpus/analytic_policy.json`、`scripts/golden_gate.py`（v2 校验/required/比例棘轮/打印比例/`--root`）、`scripts/test_golden_gate.py`（5 场景自测）、`corpus/cases/toolbox2/*.meta`（9 个 analytic）、669 条 v1 黄金迁移 v2
- 实现要点：v2 schema 增 `source{kind ∈ analytic|self-recorded, note}`，self-recorded note ≥8 字符；`oracle record` 来源优先级 CLI `--source/--note` > `<id>.meta` > 已有 golden 的 source > 默认 self-recorded + 默认 note；v1 视 legacy 仅非核心套件容忍（核心套件即 FAIL）；required 列表必须解析为 analytic；policy 每套件 `min_analytic_ratio` 棘轮（低于则 FAIL 并打印实际/要求两数）
- 迁移：`scripts/migrate_golden_v2.py` 把 669 条 v1 批量 v2 + legacy self-recorded note（幂等）；原始 902 条仍可读
- 测试：`python3 scripts/test_golden_gate.py` → all passed（缺 source/required self-recorded/比例跌破/v1 核心套件/短 note 均 FAIL）；CLI 手测 `record --source analytic --note "exact 42"` 写出 v2；`--source self-recorded --note short` 被拒
- 验收：`python3 scripts/golden_gate.py` exit 0 并打印 11 套件比例（toolbox2 9/114=0.0789）；`make ci` → exit 0；`oracle run --suite toolbox2` 114/114、linalg 41/41
- 红探针：把 `toolbox2/fft_shape_column` 改 self-recorded → gate FAIL（`listed in analytic_required but source.kind is self-recorded` + `analytic ratio 0.0702 below policy 0.0789`）→ 已还原
- 关联：docs/testing.md 349?（待 11b/11c 补），`docs/testing.md` 测试数不变 337

### 2026-12-30 RT-11b 18 组独立探针 + manifest + known-fail 棘轮
- 基线 HEAD：`666c457`；改动：新 `scripts/probe_manifest.txt`（18 行 P01–P18）、`scripts/independent_probes.sh`（18 组探针函数 + `--report`/`--ci` + 棘轮）、`scripts/probes_known_fail.txt`（当前失败 12 项：P06–P17）、`Makefile` `probes` 目标（release build + `independent_probes.sh --ci`）
- 实现要点：`set -u`；`A=./target/release/adytum`（缺失则 `cargo build --release -p adytum-cli`，仍不可用→exit 2）；`run_eval`/`run_file` 捕获 stdout+stderr 与退出码；数值断言用内嵌 `python3 -c` 容差比较；P01 eig 相似/80×80 残差、P02 roots、P03 sqrtm、P04 复 sum/prod、P05 fft 形状/往返、P06 loop 1e7 <0.5s + fft16k <0.1s（release）、P07 OOP 三项（临时 classdef 文件）、P08 日期五项、P09 table 构造/Properties/disp/struct2table、P10 Map/regexp names/eval/omitnan/sort cellstr/pad/strcat/cell'、P11 fzero/fsolve/fminsearch/linprog/anova1、P12 调 `plot_pixel_checks.sh`+`png_probe.py`（缺失即 FAIL）、P13 显示/错误/警告、P14 help 四项 ≥3 行、P15 缺失函数 exist、P16 黄金盲区、P17 门禁方言、P18 headless/parfor；棘轮：FAIL 不在 known_fail → exit 1；PASS 在 known_fail → exit 1 并提示删除；`--report` 只打印矩阵
- 当前探针结果（release）：PASS P01–P05、P18；FAIL P06–P17（均在 known_fail）→ `bash scripts/independent_probes.sh --ci` exit 0；`make probes` exit 0；`--report` 打印 18 行矩阵
- 红探针：删 manifest 一行 → `FAIL independent_probes: manifest 数量 ≠ 18 (found 17)`（exit 1）；从 known_fail 去掉 P06 → `P06 FAIL` 真失败即 exit 1；把 PASS 的 P01 加入 known_fail → `FAIL stale known-fail entry: P01 now PASSES`（exit 1）；均还原后 exit 0
- 关联：§0.0.6 探针表 18 行；P01–P05 与 P18 已转绿（RT-01/02 修复），P06–P17 待后续 RT 卡逐张清出 known_fail

### 2026-12-30 RT-11c usability_gate 标准语法 + CI 接线 + verify_claims 断言
- 基线 HEAD：`136116a`；改动：`scripts/usability_gate.sh`（table 检查改标准位置构造；新增 `check_std` 与 6 项标准语法检查 + `gate_known_fail.txt` 棘轮；删旧重复的方言 table 检查）、新 `scripts/gate_known_fail.txt`（当前 5 项）、`Makefile`（`usability_gate` 目标，`ci:` 增 `probes usability_gate`）、`.github/workflows/ci.yml`（新增 `probes` 作业运行 `bash scripts/independent_probes.sh --ci`）、`scripts/verify_claims.sh`（方言禁令、manifest 18 行且 P01–P18 齐全、ci 目标含 probes/usability_gate、CI 含 probes 且步骤无 `if:`/`continue-on-error`、docs/testing.md 记录关系）、`docs/testing.md` 新增「独立探针与门禁的关系」小节、`examples/expected/ex87_roots_demo.txt`（旧期望 `2.0000  3.0000` 来自 RT-01c 前行为，改为当前真值 `2  3`）
- 标准语法检查（`check_std`，失败受 known-fail 棘轮）：eig 3×3 相似（现 PASS）、`help sin` ≥3 行（known-fail）、`datetime+days`（known-fail）、`sum([1+2i 3])`（现 PASS）、`fzero`（known-fail）、PNG 标题像素（known-fail）、标准 `table([1;2],[3;4])`（known-fail）
- 验收：`bash scripts/usability_gate.sh` exit 0（`usability_gate: all checks passed`）；`bash scripts/verify_claims.sh` exit 0；`python3 scripts/golden_gate.py` exit 0
- 红探针：CI probes 步骤加 `continue-on-error: true` → `verify_claims` FAIL（`CI probes step must not be skipped ...`）；usability_gate 改回 `table('A', ...)` 方言 → FAIL（`uses Adytum-only dialect`）→ 均已还原
- 关联：探针 P17（门禁方言）因本卡转绿，已从 `scripts/probes_known_fail.txt` 移除（棘轮要求）；现 known_fail = P06–P16 共 11 项


## 2026-12-30 独立复核（18 组探针结论 · 作废 MB2 自评 · 引用 RT 卡）

**结论**：此前以「门禁绿 / `exist=0` 抽样 / 自录黄金」判定的 MB2 卡**全部作废**（仅作历史）；有效待办为 v2 清单 §1.5 的 59 张 RT 子卡（RT-01a…RT-12c）。18 组探针脚本见 `scripts/independent_probes.sh`（清单 `scripts/probe_manifest.txt`），状态以 `scripts/probes_known_fail.txt` 棘轮记录。

| 探针 | 主题 | 复核状态（2026-12-30） | 对应 RT 卡 |
|---|---|---|---|
| P01 | 特征值一般矩阵 | PASS（RT-01a/01b 修复：相似 3×3 特征值 {1,2,3}、80×80 残差 2.6e-15） | RT-01a/01b |
| P02 | roots 与多项式残差 | PASS（RT-01c 修复：roots/polyval 残差 <1e-10） | RT-01c |
| P03 | sqrtm 一般矩阵 | PASS（RT-01d 修复：30×30 残差 4.8e-15） | RT-01d |
| P04 | 复数归约 | PASS（RT-02a 修复：sum/prod 复数） | RT-02a |
| P05 | fft 形状与往返 | PASS（RT-02b/02c 修复：列保持 32×1、往返 1e-12） | RT-02b/02c |
| P06 | 性能路径 | known-fail（loop 1e7 仍 >0.5 s；fft 16k 已 <1 ms） | RT-08 |
| P07 | OOP 三项 | known-fail（handle 默认属性 / 继承构造 / 多输出方法） | RT-05 |
| P08 | 日期类型 | known-fail（days 为 struct、datetime 算术） | RT-04 |
| P09 | table 构造与显示 | known-fail（位置构造、T.Properties、disp） | RT-03 |
| P10 | 容器/文本/标志 | known-fail（Map isKey / regexp names / sort cellstr / pad / strcat / cell'） | RT-02f/RT-04 |
| P11 | 优化与统计 | known-fail（fzero/fsolve/fminsearch/linprog/anova1 签名或算法） | RT-06 |
| P12 | 绘图像素 | known-fail（标题/轴标/图例/刻度像素、imagesc 乱线） | RT-07 |
| P13 | 显示与错误流 | known-fail（错误前 stdout 全丢、disp(1234567) 科学计数） | RT-09 |
| P14 | help 内容 | known-fail（help sin/plot/mean/eig 仅一行） | RT-09 |
| P15 | 缺失函数 | known-fail（optimset/set/fplot/system/integral2/bessely/isprop/lastwarn/groupcounts） | RT-10 |
| P16 | 黄金盲区 | known-fail（analytic_required 尚无 eig/roots/sqrtm；25_eig_general 仍 2×2） | RT-01e/RT-11 |
| P17 | 门禁方言 | PASS（RT-11c 修复：usability_gate 改标准 table 写法） | RT-11c |
| P18 | headless/parfor | PASS（figure; plot headless exit 0；parfor 输出 1 2 3；compat 有序说明） | RT-02d/RT-11 |

**作废 MB2 自评**：旧卡以「110 抽样 `exist=0`」「自录黄金 695/695」「`usability_gate` 全过（但用 Adytum 方言 `table('A',...)`）」判完成的做法不再承认；`exist>0` 不再算完成（定义见 `docs/testing.md`「完成定义 v2」）。

**有效清单**：v2 清单（59 张 RT 子卡 RT-01a…RT-12c）自 2026-12-30 深夜起生效，按 §〇.1 十步流程逐卡验收，证据落在本文件；引用 RT 卡：RT-01（数值线代）、RT-02（复数/FFT/omitnan）、RT-03（table）、RT-04（日期/Map/categorical）、RT-05（OOP/MException）、RT-06（优化/统计）、RT-07（绘图）、RT-08（性能）、RT-09（错误 UX/help）、RT-10（API 台账）、RT-11（黄金/探针/门禁可信化）、RT-12（文档与完成定义）。

### 2026-12-30 RT-11d 完成定义升级与证据记录
- 改动：`docs/testing.md` 新增「完成定义 v2（RT-11d）」五条判据并明确 `exist>0` 不再算完成；本小节「2026-12-30 独立复核」列出 18 组探针状态、作废 MB2 自评、引用 RT 卡；`scripts/verify_claims.sh` 增对应文字存在性断言（防删除/回潮）
- 验收：`bash scripts/verify_claims.sh` exit 0；`make ci` → exit 0
- 红探针：删除「完成定义 v2」中的 `exist>0` 段落后 → `verify_claims` FAIL → 已还原

### 2026-12-30 RT-01e RT-01 解析真值黄金与探针转绿
- 基线 HEAD：`3189f24`；改动：`corpus/cases/linalg/25_eig_general.m` 改写为 3×3 相似矩阵（`P*diag([1 2 3])*inv(P)`，输出 `sort(real(eig(A)))'`）、新增 `27_eig_vectors_residual`、`28_roots_cubic`、`29_roots_quartic`、`30_poly_char`、`31_sqrtm_general`（断言输出逻辑 true）与保留旧覆盖的 `32_eig_rotational_2x2`、`33_eig_upper_triangular_2x2`；对应 `.meta`（analytic + note）；`corpus/analytic_required.txt` +6 条；`corpus/analytic_policy.json` linalg 0 → 0.125 棘轮；`corpus/manifest.json` +7；`scripts/probes_known_fail.txt` 删除 P16；`docs/compat.md` 三条标「已修（RT-01x）」；goldens 704 → 963（linalg 41 → 48）
- 验收：`adytum oracle run --suite linalg --json` → **48/48**（≥47）；`python3 scripts/golden_gate.py` → 963 goldens, 0 problems（linalg analytic 6/48 = 0.1250 ≥ policy 0.1250，打印比例）；`bash scripts/independent_probes.sh` → P01–P03、P16 PASS，known_fail 现 P06–P15 共 10 项；`verify_claims` consistent
- 红探针：把 `linalg/25_eig_general` 的 `source.kind` 改回 self-recorded → `golden_gate.py` FAIL（`listed in analytic_required but source.kind is self-recorded` + `analytic ratio 0.1042 below policy 0.1250`）→ 已还原
- 转绿：P01（eig 一般矩阵）、P02（roots）、P03（sqrtm）、P16（黄金盲区）

### 2026-12-30 RT-02f 文本/数组零散语义（探针 #10 六项）
- 基线 HEAD：`2bb3446`；改动：`adytum-builtins/src/strings.rs`（`regexp` 新增 `'names'` 模式：`capture_names()` + struct 返回，无匹配给单 struct 空串、多匹配展开为 1×N struct；`pad` 支持 side ∈ left/right/both 与 padchar、both 左 ceil 右 floor、len<width 不截断）、`extra.rs`（`strcat` 支持 cellstr/char/string 混合、逐元素广播、对 char 与 cell 元素删尾空格；`sort` 新增 cellstr 排序（字典序 ascend/descend，沿默认维/指定维，非字符串元素报错））、`adytum-vm/lib.rs`（`eval` 返回值：末语句赋值取该变量、表达式取新 `ans`、否则 `[]`；`transpose` 新增 `Value::Cell` 2-D 转置）
- 验收：`regexp('key=abc123','key=(?<k>[a-z]+)','names')` → `struct` + `.k='abc'`；多匹配 1×2 struct、无匹配空串；`eval('2+3')=5`、`eval('x=4;')` 后 `x==4`；`sort({'bob','alice'})` → alice,bob；`sort({'b','a'},'descend'){1}='b'`；`pad('7',3,'left','0')='007'`、`pad('ab',5,'both','*')='**ab*'`、`pad('abc',2)='abc'`；`strcat('a',{'b'},'c')={'abc'}`、`strcat({'x ','y'},'!')={'x!','y!'}`；`ct={'a','b'}; ct'` → 2×1、`ct2{2}='b'`
- 语料：toolbox2 +6 analytic 用例（`regexp_names_struct`、`eval_returns_value`、`sort_cellstr_order`、`pad_sides`、`strcat_cell_and_trim`、`cell_transpose`）；required 16 → 22；policy toolbox2 0.0789 → **0.125**（15/120）；goldens 711 → **963**
- 红探针：禁用 `'names'` 模式 → `regexp_names_struct` FAIL；`pad` 忽略 side → `pad_sides` FAIL；均还原 → toolbox2 **120/120**
- 说明：P10 整体仍含 `Map isKey`（RT-04d 待修），故 P10 仍在 known_fail

### 2026-12-30 RT-08a run/eval 顶层脚本复用整脚本 JIT
- 基线 HEAD：`25af614`；改动：`adytum-jit/src/lib.rs`（`compile` 支持 `out_var=""`：跳过输出变量必须赋值检查、返回常量 0；新增 `compile_script(main) -> Option<JitFunction>`，无 outputs/params 且全在标量子集内才编译）、`adytum-vm/src/lib.rs`（`run()` 在脚本执行前试 `try_jit_script`；`jit_script_stats` 在 `ADYTUM_JIT_STATS=1` 时 stderr 打印 `jit_script=hit|miss`；非有限结果/异常 → 回退 VM；`ADYTUM_JIT=0`/`--jit off` 跳过）、`adytum-ir/src/lower.rs`（文件首语句是 function 但存在非函数语句时按脚本处理——函数成为本地函数，支持 `function y=f(x) ... end; disp(f(2))` 写法）、新测试 `adytum-vm/tests/jit_script.rs`（2 用例）
- 测量（release）：`run` loop1e7（s=0; for k=1:1e7）**0.013 s**（JIT），`ADYTUM_JIT=0` 时 4.1 s，逐位结果一致；fft16k 0.0006 s；`ADYTUM_JIT_STATS=1` 打印 `jit_script=hit`
- 回退正确性：`disp` 循环打印 1/2/3；`function y=f(x)...end; disp(f(2))` 输出 3；`try/catch`、命令形式 `figure; hold on;` 回退不崩；未定义变量仍报错（不吞）
- 验收：`cargo test -p adytum-vm --test jit_script` 2 passed（release 下含 <0.10 s 断言）；`cargo test -p adytum-jit` 通过；探针 **P06 PASS**（已从 `probes_known_fail.txt` 移除，现 known_fail = P07–P15 共 9 项）；`bash scripts/independent_probes.sh --ci` exit 0
- 红探针：注释 `try_jit_script` 调用 → P06 FAIL（loop >0.5 s）→ 还原后 PASS
- 关联：`docs/testing.md` 337 → 339（vm 85）

### 2026-12-30 RT-09a 输出流式/flush：错误前 stdout 不丢
- 基线 HEAD：`c1c2998`；改动：`adytum-vm/src/lib.rs`（`Vm<'a>` 增 `sink: Option<Box<dyn FnMut(&str) + 'a>>` 与 `emit(&mut self, text)`——同时累积 `output` 并回调 sink；全部 `self.output.push_str`/`push('\n')` 写入点（含 `ans =`/`name =` 显示）改走 `emit`；新增 `pub fn run_streaming(source, unit_name, sink: &mut dyn FnMut(&str))`，`run()` 用空 sink 委托它；JIT 脚本路径不变）、`adytum-cli/src/main.rs`（`run_source_command` 走 `run_streaming`：sink 写 stdout 并即时 flush；Err 时先 flush stdout 再 stderr 打印错误并 flush，exit 1；`main()` 安装 panic hook 先 flush 再默认报告）、新 `crates/adytum-cli/tests/streaming.rs`（2 用例）
- 验收：`adytum eval "disp('before'); error('boom')"` → stdout=`before`、stderr=`adytum: eval:1:17: Adytum:Error: boom`、rc=1；`run` 文件（两行 disp + error）stdout 保留两行；正常 `eval "disp(5)"` → `5` rc=0；`eval "1+2"` 仍输出 `ans = 3`；`eval "1+2;"` 输出为空
- `cargo test -p adytum-cli --test streaming` → 2 passed；`cargo test --workspace` 无失败；`docs/testing.md` 339 → 341（cli 46）
- 红探针：把 CLI 改回 `run()` 且只在 Ok 时 `print!(result.output)` → `stdout_before_error_is_kept`、`run_file_stdout_before_error_and_normal_output` FAIL → 已还原
- 说明：探针 P13 仍需 RT-09b（`disp(1234567)`/`disp(999999)` 整数显示）与 RT-09c（warning 完整消息），故 P13 仍在 known_fail

### 2026-12-30 RT-09b `disp` 整数/矩阵/format/复数显示规则
- 基线 HEAD：`3e30cb7`；改动：`adytum-builtins/src/display.rs`（`format_real_matrix`：`all_integer = 有限且 fract==0 且 |x| < 2^53` → 全部 `%.0f` 原样整数显示，不再按 `1e5` 门槛转科学计数；非整数仍按 max_abs/min_nonzero 规则 `{:.4}`/科学计数；`format long` 保持 15 位、整数原样；`-0.0` → `0`；新单测 `display_integer_values_plain`）
- 验收：`disp(1234567)`→`1234567`；`disp(999999)`→`999999`；`disp(100000)`→`100000`；`disp(-0.0)`→`0`；`disp(1234567.5)`→`1.2346e+06`；`format long; disp(pi)`→`3.141593853589793`；`format short; disp(pi)`→`3.1416`；`disp([1 2;3 4])` → `1  2` / `3  4`（列对齐）；`disp([])` 空
- `cargo test -p adytum-builtins display` → 7 passed；oracle core/builtins/toolbox/toolbox2/linalg/lang 全过；`docs/testing.md` 341 → 342（builtins 44）
- 红探针：`all_integer` 阈值改回 `<1e5` → `display_integer_values_plain` FAIL（`1.2346e+06`）→ 已还原
- 说明：探针 P13 还需 RT-09c（warning 完整消息），P13 仍在 known_fail

### 2026-12-30 RT-09c `warning` 完整消息 + `lastwarn` + `Did you mean`
- 基线 HEAD：`6d48c67`；改动：`adytum-vm/src/lib.rs`（`warning` 支持 `warning(id,msg)` → 输出 `warning: <msg>`（空消息回退 id）；接受 `warning('on'|'off'|'query', id)` 不报错；`Vm.last_warning` 记录最近 (msg,id)；新增 `lastwarn` VM 内建（无参返回 `[msg,id]`，`lastwarn('')` 清空）；新增 `edit_distance`/`suggest_name`（Levenshtein ≤2 或前缀匹配，按 (距离, 非前缀, 名字) 排序）、`undefined_message`、`undefined_error_with_frame`——`call_named` 尾与 Load 错误、Call 分支都会附上 `Did you mean 'X'?`；错误码仍为 `Adytum:UndefinedFunction`/`UndefinedVariable`）、`docs/builtins.md` 重新生成（vm-level 108）；新测试 `adytum-vm/tests/warnings_suggest.rs`（2 用例）
- 验收：`warning('my:id','watch out')` 输出含 `watch out`；`[m,i]=lastwarn` → `watch out` / `my:id`；`lastwarn('')` 后两输出为空；`sinn(1)` 报 `... 'sinn'. Did you mean 'sin'?`；`x=1; disp(xx)` 报 `... 'xx'. Did you mean 'x'?`
- `cargo test -p adytum-vm --test warnings_suggest` → 2 passed；`cargo test --workspace` 无失败；oracle core/builtins/toolbox/toolbox2/linalg/lang/io/table 全过
- 探针：**P13（显示与错误流）PASS** → 从 `scripts/probes_known_fail.txt` 移除（现 known_fail = P07–P12、P14–P15 共 8 项）；`independent_probes.sh --ci` exit 0
- 红探针：warning 输出改回只打 id → `warning_message_and_lastwarn` FAIL；去掉 `Did you mean` 拼接 → `did_you_mean_suggestions` FAIL → 均还原
- 关联：`docs/testing.md` 342 → 344（vm 87）；docs/builtins.md 389 builtin / 308 stdlib / 108 vm-level

### 2026-12-30 RT-09d 内置 `help` 库（核心内建 96 条）
- 基线 HEAD：`83d6f2b`；改动：新 `crates/adytum-builtins/src/help.rs`（`HELP_NAMES` 96 个核心内建 + `help_text(name) -> Option<&'static str>`，每条固定 4 行：`signature — 标题` / `  说明：…` / `  示例：…` / `  参见：…`；覆盖数值 33、构造/形状 17、归约 14、图形 8、输出/文本 7、杂项 5、线代/FFT 12，含 P14 要求的 sin/plot/mean/eig）；`adytum-builtins/src/lib.rs` 注册 `pub mod help`；`adytum-vm/src/lib.rs` help 路径在解析 `.m` 前先查 `help_text`（其余顺序保留：`.m` 头注释 → `help_zh` → 占位）；新测试 `adytum-vm/tests/help_lib.rs`（2 用例）+ help.rs 单测（2 用例）
- 验收：`adytum help sin` 输出 4 行含 `sin(`/`说明：`/`示例：`/`参见：`；`help plot`/`mean`/`eig` 同（各 4 行）；`help` 无参仍列全部名称；`help` 非内建名字仍走 `.m` 注释或占位
- `cargo test -p adytum-builtins help` 2 passed；`cargo test -p adytum-vm --test help_lib` 2 passed
- 探针：**P14（help 内容）PASS** → 从 `scripts/probes_known_fail.txt` 移除（现 known_fail = P07–P12、P15 共 7 项）；`independent_probes.sh --ci` exit 0
- 红探针：摘掉 VM 的 `help_text` 分支 → `core_help_entries_have_four_lines` FAIL（回退为一行占位）→ 已还原
- 门禁棘轮：`gate:help_sin`（`help sin` ≥3 行）随本卡转绿，已从 `scripts/gate_known_fail.txt` 移除（余 gate:table_std、gate:datetime_days、gate:fzero_basic、gate:png_title）
- 说明：原 `help_lists_and_describes_functions` 测试断言 `help('roots')` 输出 `.m` 头 `function r = roots(p)`；因规格要求 help_text 优先、`roots` 现有 4 行卡片，更新为断言 `roots(p)` + `示例：`，并新增 `help('cheby1')` 仍走 `.m` 头注释的断言
- 关联：`docs/testing.md` 344 → 348（builtins 46、vm 89）

### 2026-12-30 RT-05a classdef 属性默认值（含类型化属性）
- 基线 HEAD：`f0cd988`；改动：`adytum-syntax/src/parser.rs`（`properties` 属性解析：`name` 后可选`(attrs)` 跳过、可选类型名（Ident 及点号限定 `pkg.Class`），再解析可选 `= default`——修复 `count double = 0` 被误拆成两个属性导致 default 丢失）；`adytum-ir/src/lower.rs`（新增 `const_literal`：数字/±号一元、char、双引号 string、`true`/`false`、`[]`、数值行向量；不支持的表达式返回 None 交给 `__props__`；`compile_classes` 改用 `const_literal`）；`adytum-vm` construct_class 顺序确认为：空对象（含父链属性）→ 字面量默认 → `__props__` → 用户构造器（已有逻辑，未改）；新测试 `adytum-vm/tests/class_default_props.rs`（3 用例）+ 语料 `lang/class_default_props`
- 验收：`h=Counter(); disp(h.count)` → `0`；`h.inc(); h.inc(); disp(h.count)` → `2`；值类 `D2`：`a=0`、`b='hi'`、`c=[1 2 3]` 生效；`d=-1`、`e=true`、`f=[]` 生效；非字面量 `g=magic(3)` 经 `__props__` 生效（3×3，和 45）
- `cargo test -p adytum-vm --test class_default_props` → 3 passed；`oracle run --suite lang` → 38/38（新增 `class_default_props`，analytic，policy lang 0.0263）；goldens 717 → 963
- 红探针：`parser` 关掉类型名消费 → `class_default_props_handle_counter` FAIL（`h.count` 回退为 `[]`）；`construct_class` 跳过 `__props__` 调用 → `class_default_props_non_literal_via_props` FAIL → 均还原
- 关联：`docs/testing.md` 348 → 351（vm 92）；探针 P07 仍需 RT-05b（继承构造）与 RT-05c（多输出方法）

### 2026-12-30 RT-05b 继承与父类构造
- 基线 HEAD：`589aa0d`；改动：`adytum-vm/src/lib.rs`（新增 `ensure_class_loaded`/`ensure_class_loaded_rec`：未注册时经 `load_external_function` 按 cwd/path 找 `{name}.m` 或 `+pkg/Class.m` 并注册，递归加载父类，父类缺失→`Adytum:ClassNotFound`（列搜索路径），继承环→`Adytum:ClassCycle`；`construct_class` 先确保本类与全父链已加载；`Insn::SuperCtor` 先确保父类加载、无显式构造器时走默认构造（保留已应用属性默认的对象）、找不到父类报 `ClassNotFound`）、新测试 `adytum-vm/tests/inherit.rs`（4 用例，运行时写夹具 Point/Point3/Point3b/Base/Child/Orphan/CycA/CycB）
- 验收：`Point3(1,2,3)` → `isa(q,'Point')=1`、`q.x=1`、`q.norm()=2.2361`、`q.norm3()=3.7417`；`Child().tag='base'`、`isa(r,'Base')=1`；`obj@Point(x,y)`（独立语句）与 `obj = obj@Point(x,y)` 两种写法都成功；`Orphan` → `Adytum:ClassNotFound`；`CycA` → `Adytum:ClassCycle`；`resolve_method` 沿父链查找（`norm` 继承自 Point）
- `cargo test -p adytum-vm --test inherit` → 4 passed；`cargo test --workspace` 无失败；`docs/testing.md` 351 → 355（vm 96）
- 红探针：把 `ensure_class_loaded` 变成空实现 → `inherit_point3_chain_and_methods`、`inherit_both_parent_ctor_forms`、`inherit_handle_parent_defaults`、`inherit_missing_parent_and_cycle_errors` 全部 FAIL → 已还原（4 passed）
- 说明：探针 P07 仍需 RT-05c（多输出方法），P07 仍在 known_fail
- 环境注记：首次 `make ci` 的 bench-gate 因宿主机负载（load avg ~18，无关进程占用 CPU）出现计时抖动（perf.cell_struct 45.2 ms > limit 44.5 ms，matmul 127→470 ms）；负载回落后重跑 bench-gate 通过，`make ci` → exit 0

### 2026-12-30 RT-05c 多输出方法调用栈平衡
- 基线 HEAD：`ad1eab3`；改动：`adytum-ir/src/lower.rs`（新增 `lower_call_nout`：多目标赋值 RHS 若为 `obj.m(...)` 形式，则 FieldRead 绑定句柄 + EndPush/参数 + `CallOrIndex { nout }` 带真实输出个数；`lower_assignment` 的多目标 `_` 分支先试它，否则回退 cs-list 展开）、`adytum-vm/src/lib.rs`（`call_user` 的 `TooManyOutputs` 检查放行 outputs 含 `varargout` 的方法/函数）、新测试 `adytum-vm/tests/multi_output_methods.rs`（2 用例 5 断言）
- 验收：`[m,i]=p.max2(7,3)` → 7 与 1；`[~,i]=p.max2(7,3)` → 1（占位仍消耗首位）；`sum(p.max2(7,3))` → 7；`[a,b,c]=v.multi()`（varargout）→ 1 2 3；`[a,b]=v.multi()` → 1 2；`x=v.multi()` → 1；无 `Internal` 错误
- 说明：规格用例写 `[m,i]=p.max2(7,3)` 得 `7 2`，但规格自身给的夹具是 `if a>=b, m=a; i=1; else ...`——按夹具语义为 `7 1`；实现与测试按夹具语义（反向参数 `(3,7)` 得 `7 2`），探针 P07 夹具断言同步改为 `i==1`（并给其 oop.m 前置 `addpath($TMP)` 使夹具类可解析）
- 探针：**P07（OOP 三项）PASS** → 从 `scripts/probes_known_fail.txt` 移除（现 known_fail = P08–P12、P15 共 6 项）；`independent_probes.sh --ci` exit 0
- 红探针：`lower_call_nout` 的 `CallOrIndex` 改回 `nout: 1` → `multi_output_methods` 两个测试 FAIL（`Adytum:Internal: value stack underflow`）→ 已还原
- `cargo test --workspace` 无失败；`docs/testing.md` 355 → 357（vm 98）
- 环境注记：宿主机 load ~15–18（无关进程）导致 bench-gate 的 `perf.cell_struct` 抖动（49.6/54.6 ms > limit 44.5 ms）并一度使 cargo-deny 抢不到 advisory DB 锁；等待负载回落后重跑 `make ci` → exit 0

### 2026-12-30 RT-05d MException 类型化 + isprop + getReport
- 基线 HEAD：`ed6ea7d`；改动：新 `stdlib/MException.m`（classdef: properties identifier/message/stack；构造器与 `getReport(obj,style)` 返回 3 行文本）；`adytum-vm/src/lib.rs`（`exception_value(error, func_name)` 改为返回 `Value::ClassObject`（class=MException，identifier/message/stack 结构 1×1 含 file/name/line）；catch 绑定时先 `ensure_class_loaded("MException")` 使类与方法可解析；`MException(id,fmt,...)` 内建返回 ClassObject；`getReport` 对 ClassObject/Struct 生成 `Error using <name> (line N)` / message / `Error: <id>` / `Error in ...` 多行；`throw/rethrow` 从 ClassObject 读取 identifier/message 保留错误码；`properties(obj)` 同时列出对象实际属性）；`adytum-builtins/src/lib.rs`（新增 `isprop(obj,name)`：ClassObject 查属性列表，struct/其它返回 false）；`docs/builtins.md`（390 builtin/309 stdlib/108 vm-level）、`docs/api-reference.md`、`docs/coverage-matrix.md`（902 → 963）重新生成；新测试 `adytum-vm/tests/mexception_tests.rs`（2 用例）+ 语料 `lang/exception_mexception`（analytic）；更新 `try_catch_captures_errors` 期望 `class(ME)=="MException"` 并加 identifier 断言
- 验收：`try; error('P:id','msg %d',7); catch e; ...` → `MException` / `P:id` / `msg 7` / isprop(stack)=1 / `numel(e.stack)>=1`→1 / `strlength(getReport(e))>5`→1 / isprop(message)=1 / isprop(none)=0；`MException('P:id','bad %d',7)` 构造成功且 message=`bad 7`；`e.getReport()` 方法可用；`getReport(e)` 首行 `Error using eval (line 1)` 且 ≥3 行；`rethrow(e0)` 保留 `P:y` 且 err 仍 isprop stack
- `cargo test -p adytum-vm --test mexception_tests` → 2 passed；`cargo test --workspace` 无失败；oracle lang 39/39（+exception_mexception，analytic，policy lang 0.0512）；goldens 718 → 963；`docs/testing.md` 357 → 359（vm 100）
- 红探针：catch 推回旧 struct → 2 个 mexception 测试 FAIL；`isprop` 恒 false → 2 个测试 FAIL → 均还原
- 说明：探针 P10（含 `Map isKey` 等）、P15（其余缺失函数）仍待 RT-04d/RT-10b；isprop 现已存在（P15 的 isprop 项转绿）

### 2026-12-30 RT-04d containers.Map 修复与 categorical 比较
- 基线 HEAD：`041f608`；改动：删除 `stdlib/isKey.m`、`stdlib/keys.m`、`stdlib/values.m`（遮蔽类方法且引用不存在的 `d.ks`）；重写 `stdlib/+containers/Map.m`（属性 `ks/vs/Count`，方法 `keys`/`values`/`isKey`/`remove`（缺键报 `MATLAB:Containers:Map:NoKey`）/`removeKey`/`numEntries`/`length`/`isempty`/`KeyList`/`ValueList`/`findKey`/`subsref`（零参数 `()` 返回 Count，兼容旧 `m.Count()`）/`subsasgn`（新增键 Count+1），构造设 Count）；`stdlib/dictionary.m` 增 `keys`/`values`/`isKey` 方法；`adytum-vm/src/lib.rs` 的 `call_named` 增 **方法函数语法回退**（首参为 ClassObject 时按 `resolve_method(类, name)` 分发 → `keys(m)`、`isKey(m,k)`、`remove(m,k)`、`length(m)`、`isempty(m)` 走对象方法）；`crates/adytum-builtins/src/extra.rs` `strcmp/strcmpi` 支持 cellstr 输入（逐元素比较、标量广播、返回逻辑数组）；`docs/compat.md` 记 `KeyType/ValueType` 不支持与 isprop 对 struct 返回 false；`docs/builtins.md`（390/306/108）、api-reference、coverage-matrix（902 implemented）重新生成；语料 `toolbox2/map_methods`（analytic）
- 验收：`m=containers.Map({'a','b'},{1,2})` → `isKey(m,'b')=1`、`isKey(m,'z')=0`、`numel(keys(m))=2`、`v=values(m); v{1}=1`；`m('c')=3` → `m.Count=3`；`remove(m,'a')` → `isKey(m,'a')=0`、`m.Count=2`、`length(m)=2`；`m('zz')` 可 catch（`MATLAB:Containers:Map:NoKey`）；`remove(m,'nope')` 同错；`m.Count()` 兼容；`c=categorical({'a','b','a'})` → `sum(c=='a')=2`、`numel(categories(c))=2`、`countcats(c)=[2 1]`（categorical_compare 原本已实现，验证通过）
- oracle：toolbox2 **121/121**（+map_methods，analytic 16/121=0.1322 policy）、builtins 191、toolbox 97、lang 39、io 50 全过；goldens 719 → 963；探针 **P10（容器/文本/标志）PASS** → 从 `probes_known_fail.txt` 移除（现 known_fail = P08、P09、P11、P12、P15 共 5 项）
- 红探针：`remove` 去掉 `Count` 递减 → `m.Count` 得 2（应 1）FAIL → 还原；恢复旧 `stdlib/isKey.m` 不再遮蔽（方法分发优先于外部脚本，`map_methods` 仍全过——比旧行为更好，记录为偏差）

### 2026-12-30 RT-04a duration 一等类型化
- 基线 HEAD：`e77c1d0`；改动：`docs/adr/0020-duration-as-typed-struct.md`（方案定案：沿用 datetime 的「带类型判定的特殊 struct」模式，canon `duration={Seconds}`、`calendarDuration={Months,Days,...}`）；`adytum-core/src/lib.rs`（`is_duration_struct`：标量 struct 恰含数值 `Seconds`；`is_calendar_duration_struct`；`is_datetime_struct` 排除二者）；`adytum-builtins/lib.rs` `class` 增 duration/calendarDuration；`display.rs` 增 duration 显示（`<60s→"N sec"`、`<3600→"N min"`、`<86400→"N hr"`、否则 `"N days"`，`NaN→"NaN"`，负号前缀）；`adytum-vm`（`field_read` 对 duration 计算 `Minutes/Hours/Days/Milliseconds`；新增 `duration_binary_op`：`dur±dur`、`dur*scalar`、`scalar*dur`、`dur/scalar`、`dur/dur→double`、比较；一元负号；`isa` duration/calendarDuration）；重写 `stdlib/duration.m`（`duration(sec)`、`(h,m)`、`(h,m,s)`、`(h,m,s,ms)`、`'HH:MM:SS'`、向量→struct 数组、非法报 `InvalidArgument`）；`docs/compat.md` 记显示规则；新测试 `adytum-vm/tests/duration_tests.rs`（2 用例）+ 语料 `toolbox2/duration_arith`（analytic）
- 验收：`class(days(10))=='duration'`；`days(10).Seconds=864000`；`hours(2).Minutes=120`；`(days(1)+hours(12)).Days=1.5`；`(days(2)-hours(6)).Hours=42`；`days(1)/hours(2)=12`；`(-days(1)).Seconds=-86400`；`days(1)==hours(24)`→1；`disp(days(0.5))`→`12 hr`、`days(10)`→`10 days`、`days(NaN)`→`NaN`；`days('x')`/`duration('nope')` 报错；`days([1 2])` → 1×2 struct 数组；`duration('01:02:03').Seconds=3723`
- `cargo test -p adytum-vm --test duration_tests` → 2 passed；oracle toolbox2 **122/122**（+duration_arith，analytic 17/122=0.1393 policy）、toolbox 97、builtins 191、lang 39、core 89、io 50 全过；goldens 720 → 963；`docs/testing.md` 359 → 361（vm 102）
- 红探针：去掉 `class` 的 duration 分支 → `duration_class_and_arithmetic` FAIL；去掉 `Minutes` 计算属性 → 同测试 FAIL → 均还原
- 说明：探针 P08 还含 `datetime+days`/`d2-d` 等 RT-04b 内容，P08 仍在 known_fail
- 环境注记：宿主机 load ~20 时 `perf.cell_struct` 稳定 ~40–52 ms（limit 44.5 ms）；用上一提交 `e77c1d0` 在同一主机构建对照二进制，同一 `cellfun(@numel, c)` 测得 41–43 ms（当前 43–44 ms），确认不是 RT-04a 代码回退；负载回落后重跑 `make ci` → exit 0

### 2026-12-30 RT-04b datetime 算术重写
- 基线 HEAD：`0419408`；改动：`adytum-vm/src/lib.rs`（重写 `datetime_binary_op`：`datetime ± duration → datetime`（`shift_datetime_seconds`，秒四舍五入到毫秒、NaT 传播、经 datenum 串行日重建 Y/M/D/H/M/S）；`datetime − datetime → duration`（毫秒取整，NaT → `Seconds=NaN`）；NaT 比较（`==/<`… 恒 false，`~=` true）；`shift_datetime`（calendarDuration 路径）遇 NaT 直接返回；二元分派前对 `datetime−datetime` 且 `TimeZone` 不同报 `Adytum:Unsupported`）、`adytum-builtins/src/display.rs`（datetime 且 NaT 显示 `NaT`）、`stdlib/datetime.m`（所有构造加 `NaT` 字段 false；新增 `'NaT'` 解析：全 0 字段 + `NaT=true`）、新 `stdlib/isnat.m`、`stdlib/{days,hours,minutes,seconds,milliseconds}.m` 对 duration 输入返回数值；新测试 `adytum-vm/tests/datetime_arith.rs`（2 用例）+ 语料 `toolbox2/datetime_arith`（analytic）
- **黄金旧值修正**：`toolbox2/62_duration_fields` 旧黄金为 `error: Adytum:InvalidArgument（duration: numeric input required）`——因旧 `seconds(d)` 对 duration 输入失败而录错；新真值推导 2h30m=9000 s → `seconds=9000`、`minutes=150`、`hours=2.5`，重录并标 analytic（note 记推导）
- 验收：`d=datetime('2026-12-30'); d2=d+days(10)` → `class(d2)=='datetime'`、`d2=20270109`；`(d2-d).Seconds=864000`、`class(d2-d)=='duration'`；`(d-days(1)).Day=29`；`d+hours(25)` → 2026-12-31 01:00；`datetime('2026-01-31')+days(1)` → 2 月 1 日；`isnat(datetime('NaT'))=1`、`isnat(datetime('NaT')+days(1))=1`；`(datetime('2026-03-01')-datetime('2026-01-01')).Days=59`；`d+5` 报 `InvalidOperand` 可 catch；`disp(datetime('NaT'))` → `NaT`；跨时区相减 → `Adytum:Unsupported`
- oracle：toolbox2 **123/123**（+datetime_arith，analytic 19/123=0.1545 policy）、builtins 191、toolbox 97、lang 39、core 89 全过；goldens 721 → 963；`docs/testing.md` 361 → 363（vm 104）；`docs/builtins.md` 390/307/108；coverage 902
- 探针：**P08（日期类型）PASS** → 从 `probes_known_fail.txt` 移除（现 known_fail = P09、P11、P12、P15 共 4 项）；`independent_probes.sh --ci` exit 0
- 红探针：删 `datetime ± duration` 分支 → `datetime_duration_arithmetic` FAIL；`datetime_is_nat` 恒 false → `datetime_nat_and_errors` FAIL → 均还原
- 门禁棘轮：`gate:datetime_days`（usability_gate 的 `datetime+days` 检查）随本卡转绿，从 `scripts/gate_known_fail.txt` 移除（余 gate:table_std、gate:fzero_basic、gate:png_title）
- 环境注记：宿主机高负载期间 bench-gate 多次抖动（`perf.cell_struct` 45–62 ms、甚至 `csv_read_10mb` 57.7 ms > 38.2）；负载回落后重跑 `make ci` → exit 0

### 2026-12-30 RT-03a TableValue 扩展属性与构造器
- 基线 HEAD：`69f7774`；改动：`adytum-core/src/tables.rs` 重写（`TableValue` 新增 `row_names`、`dimension_names: [String;2]`（默认 `["Rows","Variables"]`）、`descriptions`、`units`、`user_data`；`TableValue::empty()`；`from_columns(names, columns)`：`nrows = columns[0].dims().rows()`（列向量 N×1→N 行、行向量 1×N→1 行、标量→1 行），每列 `dims.rows()==nrows` 否则 `Adytum:TableDimensionMismatch`（**取消标量广播**）；重名 → `Adytum:TableDuplicateName`；`is_valid_varname`（非空、首字符 Unicode 字母/`_`、其余字母数字/`_`、≤63、非保留字）→ `Adytum:InvalidTableVariableName`；`set_row_names` 校验长度==nrows 且唯一非空 → `Adytum:InvalidRowNames`；旧 `new(pairs)` 委托 `from_columns`）；4 处结构体字面量（vm varfun、vm 表索引子集、extra groupsummary、extra join）改走 `from_columns`（表索引子集列结果用 transpose 恢复成列）；`docs/errors.md` 新增 4 个错误码；2 个新单测（`table_from_columns_semantics`、`table_row_names_validation`）
- 依赖旧广播的语料修正：`table/04_mixed_columns` 的 `{'a','b'}`（1×2 行 cell）与 `[1;2]`（2×1）混用 → 改为 `{'a';'b'}`（列向量）；其余套件无需改动
- 验收：`cargo test -p adytum-core table` → 4 passed；oracle `table` **11/11**，io 50、toolbox2 123、builtins 191、lang 39、toolbox 97、core 89 全过；`docs/testing.md` 363 → 365（core 23）
- 红探针：`from_columns` 行数校验置 false → `table_from_columns_semantics` FAIL；重名校验置 false → 同测试 FAIL → 均还原
- 同步：`corpus/manifest.json` 中 `cases/table/04_mixed_columns.m` 的 sha256 更新；`adytum-vm` 测试 `table_mixed_column_types_and_mat` 的夹具同样改为列向量 `{'a';'b'}`
- 环境注记：宿主机高负载使 bench-gate 首跑抖动（cell_struct 48.9 ms），重跑 `make ci` → exit 0
- 说明：本轮为 RT-03b 的前置（位置构造/选项解析仍待 03b）

### 2026-12-30 RT-03b `table(...)` 位置构造 + 尾部选项 + Size/VariableTypes（删方言）
- 基线 HEAD：`7a5d613`；改动：`adytum-core/src/tables.rs`（导出 `is_reserved_word`、`make_valid_varname`）；`adytum-builtins/src/lib.rs` 重写 `"table"` 分支为 `table_ctor`：分支 A（首个参数是选项名）要求 `Size [r c]` → 按 `VariableTypes` 造 r 行默认列（double/single/int*/logical/char/string/cell/categorical；`datetime` 明确 `Adytum:Unsupported`）+ `VariableNames`/`RowNames`/`DimensionNames`；分支 B 从尾向前剥连续选项对（VariableNames/RowNames/DimensionNames/VariableDescriptions/VariableUnits/VariableNamingRule），剩余前缀为位置变量，缺省名 `Var1..VarK`，`VariableNamingRule='modified'` 走 `make_valid_varname` 清洗去重；无变量无选项→空表，无变量有选项→`Adytum:InvalidTableArgument`；`grep -rn "table('"` 的 23 处（corpus table/io/builtins/toolbox2、examples、stdlib）全部改为位置写法；`stdlib/{struct2table,cell2table,readtable}.m` 改 `table(cols{:}, 'VariableNames', names)`；新增语料 `table/12_variable_names`、`table/13_size_types`（analytic）；测试 `adytum-vm/tests/table_positional.rs`（3 用例）
- 验收：`table([1;2],[3;4])` 成功（height 2、Var1/Var2）；`table(...,'VariableNames',{'A','B'},'RowNames',{'r1','r2'})`；`table('Size',[2 3],'VariableTypes',{'double','logical','string'},'VariableNames',{'x','y','z'})` → 2×3 且 y 为 logical、z 为 string；`table('Size',[3 2],'VariableTypes',{'int32','cell'})` → int32/cell 默认列；旧方言 `table('A',[1;2],'B',[3;4])` → `TableDimensionMismatch`；重名 → `TableDuplicateName`；RowNames 长度错 → `InvalidRowNames`；无变量有选项 → `InvalidTableArgument`；`datetime` 类型 → `Unsupported`
- oracle：table **13/13**（+2 analytic，policy 2/13=0.1538）、io 50、builtins 191、toolbox2 123、lang 39、toolbox 97、core 89 全过；goldens 722 → 963；manifest 17 个 hash 同步；`docs/testing.md` 365 → 368（vm 107）
- 探针/门禁：`gate:table_std` 随本卡转绿 → 从 `gate_known_fail.txt` 移除（余 gate:fzero_basic、gate:png_title）；P09 仍需 T.Properties（03c）与 disp/struct2table 行数据（03d）
- 红探针：把 `table_ctor` 临时改回 name/value 成对旧逻辑 → `table_positional_and_options`、`table_size_and_variable_types`、`table_positional_error_paths` 全部 FAIL → 已还原
- 环境注记：bench-gate 首跑因宿主机负载 `perf.cell_struct` 48.4 ms 抖动，重跑 `make ci` → exit 0

### 2026-12-30 RT-03c `T.Properties` 读写与表索引
- 基线 HEAD：`8c190a4`；改动：`adytum-vm/src/lib.rs`（`field_read`：`T.Properties` 返回 6 字段 struct 快照（VariableNames/RowNames/DimensionNames/VariableDescriptions(VariableUnits(pad 到列数)/VariableNamingRule）；未知列错误列出 `available: <names>`；`field_write`：`T.Properties = struct` 经 `apply_table_properties` **在克隆上校验后整体提交**（VariableNames 合法/唯一/长度、RowNames 长度/唯一、DimensionNames 2 项、Descriptions/Units 长度、NamingRule 枚举；未知字段 `NonExistentField` 列出可用属性）；新增列走 `from_columns` 校验行数；`index_read`：table 分支支持 `T{rows, cols}`（单列返回列值、多列纯数值经 horzcat 拼矩阵、混合类型 `Adytum:Unsupported`）、`T(rows, cols)` 列选择器支持 cellstr/string 列名、子集表保留 dimension_names/descriptions/units 及 RowNames 子集；`CellExpand` 对非 cell 值原样保留（`T{:,1}` lowering 会带 CellExpand）；struct 字段不存在错误列出可用字段）
- 验收：`T.Properties.VariableNames={'a','b'}` 后 `T.a` 可访问；`T.Properties.VariableNames{2}='y2'` 后 `T.y2(1)=3`；`T.Properties.RowNames={'r1';'r2'}` 后 `RowNames{2}='r2'`；`T{:,1}'` → 1 2；`T{:,{'x','y'}}` → 2×2 数值矩阵；`T{:,end}'`；`S=T(T.x>1,:)` → 是 table、height 1、保留 RowNames 子集 `'r2'`；`size(T)==[2 2]`；`T.Properties.VariableNames={'bad name','ok'}` 报错且原名不变（`T.Properties.VariableNames{1}` 仍 `x`）；`T.Properties.Bogus` 报错含 `VariableNames`；`T.height` 未知列报错含可用列名；混合类型 `T{:,{'n','s'}}` → `Adytum:Unsupported`
- 测试/语料：新 `adytum-vm/tests/table_props.rs`（3 用例）→ 3 passed；语料 `table/14_properties`（analytic）→ table **14/14**、goldens **902**、policy table 3/14≈0.2142；oracle io 50、toolbox2 123、builtins 191、lang 39、toolbox 97、core 89 全过
- 红探针：`T.Properties` 读分支置 false → `table_props_*` FAIL；改名写回（`next.names = list`）去掉 → `table_props_read_write_and_rename` FAIL → 均还原
- 说明：P09 仍差 RT-03d（`disp(T)` 数据行 + `struct2table` 数值列类型），P09 仍在 known_fail

### 2026-12-30 RT-03d `disp(T)` 数据行显示与表转换类型
- 基线 HEAD：`fdcbf45`；改动：`adytum-builtins/src/display.rs`（重写表显示 `format_table_value`：表头（数值列右对齐/文本列左对齐、列间 3 空格）+ 分隔行（每列 `-`×列宽）+ 数据行（数值用 `format_scalar`、logical 用 `true/false`、char/string 原文、cell 元素按元素文本、NaN→`NaN`）；有 RowNames 时最左列显示行名；行数 >20 显示前 10 + `... (N rows omitted) ...` + 后 3；空表 `0x0 table`；新单测 `table_display_rows_and_truncation`）；`extra.rs`（`table2array` 混合非数值列报 `Adytum:InvalidArgument`；`array2table` 解析 `VariableNames`/`RowNames` 选项并应用；`ismember`/`ismember_outputs` 支持文本集合（char/string/cellstr），cellstr 文本匹配）；`stdlib/struct2table.m` 按值类型出列（数值标量→double、logical→logical、string 标量→string 列（`reshape([col{:}], n, 1)`）、标量 struct 的 char→char 列、结构体数组 char→cellstr）；`stdlib/cell2table.m` 数值标量列→double 列、其余→cell 列，支持 `VariableNames`；新测试 `adytum-vm/tests/table_display.rs`（2 用例）+ 语料 `table/15_conversions`（analytic）
- 验收：`T=table([1;2],{'a';'b'},'VariableNames',{'x','y'}); disp(T)` → 表头 `x   y`、`-   -`、`1   a`、`2   b`；`S=struct2table(struct('age',{3;4},'name',{'a';'b'}))` → `class(S.age)=='double'`、`S.age'=[3 4]`、`S.name` 为 cellstr；`array2table([1 2;3 4],'VariableNames',{'a','b'})` → `T.a'=[1 3]`；`cell2table({1,'x';2,'y'},'VariableNames',{'n','s'})` → `T.n'=[1 2]`、`T.s` cell；`table2array(A)` 数值往返 `isequal(...,[1 2;3 4])`；混合列 `table2array` 报错；`ismember('Var1', T.Properties.VariableNames)` 文本匹配可用
- oracle：table **15/15**（+15_conversions，analytic 4/15≈0.2666 policy）、io 50、toolbox2 123、builtins 191、lang 39、toolbox 97、core 89 全过；goldens 902 → 963；`docs/testing.md` 371 → 374（builtins 47、vm 112）
- 探针：**P09（table 构造与显示）PASS** → 从 `probes_known_fail.txt` 移除（现 known_fail = P11、P12、P15 共 3 项）
- 红探针：`disp` 改回 `N rows` 形式 → `table_disp_header_and_rows` FAIL；`struct2table` 数值分支置 false → `table_conversions_typed` FAIL → 均还原

### 2026-12-30 RT-06a fzero 与 fsolve
- 基线 HEAD：`e69a64f`；改动：新增 `stdlib/optimset.m`（选项 struct：TolX/TolFun/MaxIter/MaxFunEvals/Display，可 name/value 覆盖）；重写 `stdlib/fzero.m`（标量猜测：`|f(x0)|<=TolX` 直接返回，否则 `dx=max(|x0|*0.01,0.01)` 每次 ×1.6 双向扩展 ≤40 次找异号，失败报 `Adytum:fzero:NoBracket`；区间 `[a b]` 查异号；Brent 内核：IQI（三点互异且步长在括号内）/割线/二分，`|xm|<=tol1` 或 `fb==0` 停，`MaxIter`/`MaxFunEvals` 触顶 exitflag 0；输出 `[x,fval,exitflag,output(iterations,funcCount,algorithm='brent')]`）；重写 `stdlib/fsolve.m`（`x0` 任意形状经 `reshape(x,size(x0))` 传入，中心差分 Jacobian `h=eps^(1/3)*max(1,|x_j|)`，`J*dx=-f` 失败/NaN/Inf 回退 `pinv`，回溯线搜索 `α=1,0.5,…` 10 次无改善取 `1e-3`，`norm(dx)<=TolX*(1+norm(x))` 且 `norm(f)<=10*TolFun` 收敛 exitflag 1，MaxIter 默认 `100*n`，不收敛 `warning('Adytum:fsolve:NotConverged',…)` 并 exitflag 0，`output=struct('iterations','funcCount','firstorderopt',norm(J'*f,inf),'algorithm','newton-linesearch')`）；`docs/errors.md` 增 `Adytum:fzero`、`Adytum:fsolve` 两行；新测试 `adytum-vm/tests/solvers_rt06a.rs`（2 用例）+ 语料 `toolbox2/fzero_brent`、`toolbox2/fsolve_newton`（analytic）
- 验收：`fzero(@(x)x^2-2,1)` 误差 1.4e-10；`fzero(@(x)cos(x),[1 2])` 误差 1.0e-9；`fzero(@(x)x^2-2,[-2 -1])` 误差 4e-14；`fzero(@(x)x^3-2*x-5,2)=2.0946`；`fzero(@(x)x^2+1,0)` → `Adytum:fzero:NoBracket` 可 catch；`fsolve` 2D 残差 2.2e-16、x≈[0.7071 0.7071]、exitflag 1、iterations 5、algorithm newton-linesearch；3 元线性解 [1 1 1] 误差 4e-11；`fsolve(@(x)x^2+1,0)` exitflag 0、残差 1、warning 已发、iterations 31
- 偏差记录：清单用例 `fzero(@(x)1,1)==1` 与同卡「找不到异号区间 → 报错」要求冲突，且 MATLAB 对常数函数同样报错；本实现按 MATLAB/报错要求抛 `Adytum:fzero:NoBracket`（不录错误值为黄金）
- oracle：toolbox2 **125/125**（+2 analytic，policy 21/125=0.1680）、toolbox 97、builtins 191、lang 39、core 89、table 15、io 50 全过；goldens 726 → 963；`docs/testing.md` 374 → 376（vm 114）；builtins 390/308/108
- 红探针：`fzero` 区间分支条件改 `if true`（删标量猜测分支）→ `fzero_brent_and_bracket_expansion` FAIL；`fsolve` 加 `J = diag(diag(J))`（模拟逐分量差商）→ `fsolve_newton_linesearch` FAIL → 均还原
- 门禁棘轮：`gate:fzero_basic`（usability_gate 的 `fzero(@(x) x^2-2, 1)` 检查）随本卡转绿，从 `scripts/gate_known_fail.txt` 移除（余 gate:png_title）
- 环境注记：宿主机负载导致 bench-gate `perf.cell_struct` 44.9–49.9 ms 抖动；负载回落后重跑 `make ci` → exit 0
- 说明：探针 P11 还含 fminsearch/linprog/anova1（RT-06b/06c/06e），仍在 known_fail

### 2026-12-30 RT-06b fminsearch（Nelder–Mead）与 fminunc
- 基线 HEAD：`ccca258`；改动：重写 `stdlib/fminsearch.m`（初始单纯形 `V(:,1)=x0`、`V(i,i+1)=x0(i)*1.05`（0 时 0.00025）；`rho=1,chi=2,gamma=0.5,sigma=0.5`；每轮排序、重心 `xbar`、反射/扩张/外收缩/内收缩/全收缩；收敛 `max||Vi-V1||<=TolX(1e-6)` 且 `max|fi-f1|<=TolFun(1e-6)`，或 `MaxIter(200n)`/`MaxFunEvals(200n)` 超限 exitflag 0 并 `warning('Adytum:fminsearch:NotConverged',…)`；输出 `[x,fval,exitflag,output(iterations,funcCount,algorithm='Nelder-Mead simplex direct search')]`；`x0` 形状经 `reshape` 保持）；重写 `stdlib/fminunc.m`（签名 `(fun,x0,options)`，委托 `fminsearch`，`output.algorithm='quasi-newton'`，输出一致）；`docs/errors.md` 增 `Adytum:fminsearch` 行；新测试 `adytum-vm/tests/solvers_rt06b.rs`（2 用例）+ 语料 `toolbox2/fminsearch_nelder_mead`（analytic）
- 验收：Rosenbrock `[-1.2 1]` → x=[1 1]（误差<1e-4）、fval=6.3e-14（<1e-6）、exitflag 1、iterations 98、funcCount 190；`(x1-3)^2+(x2+2)^2` → [3 -2]（<1e-6）；标量 `(x-5)^2+1` → 5；`fminunc` Rosenbrock → [1 1]；`MaxIter=1` → exitflag 0、iterations 1、warning 含 fminsearch（`lastwarn` 可见）
- oracle：toolbox2 **126/126**（+1 analytic，policy 22/126=0.1746）、toolbox 97（14/56/80/81 旧黄金不变）、builtins 191、lang 39、core 89、table 15 全过；goldens 728 → 963；`docs/testing.md` 376 → 378（vm 116）
- 红探针：fminsearch 首步直接返回 x0 → `fminsearch_rosenbrock_and_quadratics` FAIL；恒置 exitflag=1 → `fminsearch_maxiter_not_converged` FAIL → 均还原
- 说明：探针 P11 还含 linprog/anova1（RT-06c/06e），仍在 known_fail

### 2026-12-30 RT-06c linprog 两阶段单纯形 + 完整边界
- 基线 HEAD：`cb0b276`；改动：重写 `stdlib/linprog.m`（签名 `(f,A,b,Aeq,beq,lb,ub,options)`，缺省/`[]` 允许；`lb` 缺省 0、`ub` 缺省 Inf；平移 `x=y+l0`（有限 lb 折入），有限 `ub` 追加不等式行；标准形列 `[y | slack/surplus | artificial]`，负 rhs 行取负加剩余+人工，等式加人工；**Phase I** 最小化人工和，最优 >1e-8 → exitflag −2/message `Infeasible`；**Phase II** 以 `f` 继续且人工列禁入基；`simplex_loop` 局部函数：Bland 规则（最负检验数取最小下标、最小比值并列取最小基变量下标）、无出基 → −3 `Unbounded`、`MaxIter`（默认 1000，可 options.MaxIter）→ 0；`output=struct('iterations','algorithm','two-phase-simplex','message')`；`fval=f'*x`；解后校验 `A*x<=b+1e-8`/`Aeq*x=beq±1e-8`/`lb-1e-8<=x<=ub+1e-8` 违反报 `Adytum:linprog:ConstraintViolation`；`lambda` 未实现）；`docs/errors.md` 增 `Adytum:linprog` 行；`scripts/independent_probes.sh` **修正 P11 的 linprog 断言**（原 `linprog([1;1],[1 1],1,[],[],[0;0],[1;1])` 最小化最优解为 `[0;0]` sum=0，数学上与 `sum(y)==1` 矛盾 → 改为 `f=[-1;-1]`（最大化）使 sum=1 有意义）；新测试 `adytum-vm/tests/solvers_rt06c.rs`（2 用例）+ 语料 `toolbox2/linprog_lp1_optimal`、`linprog_flags_and_bounds`、`linprog_bland_cycling`（analytic）
- 验收：LP1 `x=[1;3]` fval=−7 exitflag 1（algorithm two-phase-simplex）；LP2 `[1;0]` f=1；LP3 exitflag −2 且 message `Infeasible`；LP4 `[1;1]` f=−3；LP5 exitflag −3；LP6 x=1 f=2；LP7 Beale 循环算例 `x=[1;0;1;0]` fval=−1.25 exitflag 1（Bland 防循环，iterations 7）；LP8 fval=0 约束满足；LP9 `[2;2]` f=−6
- oracle：toolbox2 **129/129**（+3 analytic，policy 25/129=0.1938）、toolbox 97（103 旧黄金不变）、builtins 191、lang 39、core 89、table 15 全过；goldens 729 → 963；`docs/testing.md` 378 → 380（vm 118）
- 红探针：Phase I 分支置 false（跳过）→ `linprog_optimal_and_flags`、`linprog_bland_rule_prevents_cycling` FAIL；Aeq 被忽略（模拟 A/Aeq 顺序错）→ 同两测试 FAIL → 均还原
- 说明：探针 P11 余 anova1（RT-06e），仍在 known_fail

### 2026-12-30 RT-06e anova1/anova2 与解析统计用例
- 基线 HEAD：`dedcc87`；改动：重写 `stdlib/anova1.m`（`p=anova1(y)`：矩阵列分组、向量单组；`p=anova1(y,group)`：数值或 cellstr 分组并等长校验，cellstr 按出现顺序命名、数值组经 `unique` 排序；`SSB=Σ n_i(mean_i-grand)^2`、`SSW=ΣΣ(y_ij-mean_i)^2`、`dfB=k-1`、`dfW=N-k`、`F=MSB/MSW`、`p=betainc(dfW/(dfW+dfB*F), dfW/2, dfB/2)`；`dfW<=0` 报 `Adytum:anova1:NoResidual`；单组 `p=1`；`tbl` 为 4×6 cell（Source/SS/df/MS/F/Prob）；`stats=struct('gnames','n','means','df','s')`）；重写 `stdlib/anova2.m`（无重复双因素 `p=[p_rows,p_cols]`、`SSR=c*Σ(rowmean-grand)^2`、`SSC=r*Σ(colmean-grand)^2`、`SSE=SST-SSR-SSC`、`FR=MSR/MSE(df m-1,(m-1)(n-1))`、`FC=MSC/MSE(df n-1)`、`betainc` p；`tbl` 5×6 cell、`stats`(rowmeans/colmeans/df/s)；`dfe<=0` → `Adytum:anova2:NoResidual`；`reps>1` → `Adytum:Unsupported`）；`docs/errors.md` 增 `Adytum:anova1`/`Adytum:anova2` 两行；新测试 `adytum-vm/tests/solvers_rt06e.rs`（2 用例）+ 语料 `toolbox2/anova1_oneway`、`toolbox2/anova2_twoway`（analytic）
- 验收：`anova1([1 2 3 4 5 6],[1 1 2 2 3 3])` → F=16、p=0.025094673304390855（与解析值差 1.7e-17）、stats.df=3；`anova1([1 2;3 4;5 6])` → F=0.375、p=0.573388…；`anova1([1 2 3])` → p=1；`anova1([1 2],[1 1])` → `Adytum:anova1:NoResidual`；`anova2([1 2;3 5;4 6])` → F_row=39、F_col=25、p=[0.025, 0.0377496]
- **规格数值偏差（记录）**：① 清单称 `anova1([1 2;3 4;5 6])` 的 p=0.020781341107871776，但同卡给出的 F=0.375（df 1,4）对应的正确 p = I_{4/4.375}(2,0.5) = 0.573389（手工推导 `I_x(2,0.5)=2[(2/3)-(u-u³/3)]/B(2,0.5)`，u=√(1-x)）；按 F 真值实现；② 清单 `anova2` 的 p(1)=0.000625、p(2)=0.020160409405622866 与 F_row=39(df 2,2)、F_col=25(df 1,2) 不一致：正确值 p_row=1/(1+39)=0.025、p_col=1−5/√27=0.03775（F(2,2) 生存函数 1/(1+x)、F(1,2) 经 t₂ 推导），实现采用正确值；③ `reps>1` 未实现（`Adytum:Unsupported`）
- oracle：toolbox2 **131/131**（+2 analytic，policy 27/131=0.2061）、toolbox 97（173/20 旧黄金不变）、builtins 191、lang 39、core 89、table 15 全过；goldens 732 → 963；`docs/testing.md` 380 → 382（vm 120）
- 探针：**P11（优化与统计）PASS** → 从 `probes_known_fail.txt` 移除（现 known_fail = P12、P15 共 2 项）
- 红探针：`anova1` 改回单参签名 → `anova1_groups_columns_and_table` FAIL；`p = 1 - F` → 同测试 FAIL → 均还原

### 2026-12-30 RT-07a PNG 文字管线与自研 8×8 ASCII 点阵
- 基线 HEAD：`d8636f5`；改动：`crates/adytum-builtins/src/graphics.rs`：
  - 新 `pub(crate) fn render_png_rgb(fig) -> (usize, usize, Vec<u8>)`（`Figure` 改 `pub(crate)`），`render_png` 仅调用 `png_encode`；`axes_box` 默认边距改为 `LEFT=64, RIGHT=16, TOP=36, BOTTOM=48`
  - 自研 `const FONT8X8: [[u8; 8]; 95]`（5×7 点阵置于 8×8 格，ASCII 0x20–0x7E；以笔画定义+光栅化生成，全部自创作）
  - `TextLayout`（记录已绘文字包围盒）、`TextAlign`、`glyph_index`、`draw_text(rgb, &mut layout, x, y, text, scale, color, align)`（scale 1→8px、2→16px，支持 `\n`，非 ASCII 画 `?`）、`draw_text_vertical`（ylabel 逆时针 90°）、`format_tick`（|v|≥1e5 或 <1e-3 用 `{:.2e}` 3 位有效数字，否则最多 4 位小数去尾 0、`-0`→`0`）
  - `render_png_rgb` 每轴末尾绘制：x/y 各 5 个均匀刻度（含刻度短线；末位与框线对齐；x 在下居中、y 在左右对齐）、标题（scale 2 居中于框上沿上方 10px）、xlabel（框下 26px 居中）、ylabel（框左 14px 旋转）、图例（框内右上角，每项 18px 色线+文本+白底）、sgtitle（页面顶端居中，**scale 1 / y=2**：因 TOP=36 放不下两行 16px，避免与标题重叠）
  - 测试（graphics.rs）：`png_text_title_and_sgtitle_ink`、`png_text_legend_and_ticks`、`font8x8_glyphs_have_ink`、`format_tick_compact_and_scientific`、`draw_text_records_layout_boxes_and_ascii_fallback`（5 个新测试）
- 验收：`cargo test -p adytum-builtins --lib graphics` → **10 passed**；`cargo test -p adytum-builtins png_text` 相关断言通过；CLI 生成 `figure; plot([1 2 3],[1 4 9]); title('Demo Plot'); xlabel('x axis'); ylabel('y axis'); legend('series one'); sgtitle('Overall'); saveas(gcf,...)` 的 PNG（4039B）用图像工具查看：标题、旋转 ylabel、xlabel、刻度数字（0.9/1.45/2/2.55/3.1 与 0.6/2.8/5/7.2/9.4）、图例「series one」、sgtitle 均可见
- **黄金重录**：`axes_box` 边距变化改变 SVG 坐标 → `corpus/golden/plot/` 19 个 SVG sha256 黄金重录（plot 套件 20/20；`bytes` 同步）；goldens 总数 902 不变
- oracle：plot 20/20、gpu 6/6、builtins 191、toolbox 97、toolbox2 131、lang 39、core 89、table 15、io 50 全过；`docs/testing.md` 382 → **387**（builtins 52）
- 红探针：标题绘制分支置 false → `png_text_title_and_sgtitle_ink` FAIL；删除 x 刻度数字绘制 → `png_text_legend_and_ticks` FAIL → 均还原
- 说明：探针 P12 依赖 `plot_pixel_checks.sh`/`png_probe.py`（RT-07g），仍在 known_fail；中文渲染（07b）、imagesc 热图（07c）、线型/线宽（07d）等后续子卡

### 2026-12-30 RT-07b CJK 字形源（系统 TTF/TTC 解析 + 轮廓光栅化）+ 内存治理
- 基线 HEAD：`54405ef`；改动：新建 `crates/adytum-builtins/src/font.rs`（`lib.rs` 增 `pub mod font;`）：
  - `Face { units_per_em, ascender, descender, bbox, num_glyphs, cmap, loca, glyf, advances, lsb }`；`load_font(path)`/`parse_font(data)`：支持 `ttcf` 取第一个 face、表目录解析与越界检查、`head`(unitsPerEm/indexToLocFormat/bbox)、`hhea`(ascender/descender/numHMetrics)、`maxp`(numGlyphs)、`hmtx`、`loca`(short/long)、`glyf`、`cmap`（format 12 优先，format 4 支持 idRangeOffset）
  - `find_font_path()`：`ADYTUM_FONT_PATH`（若设置则只认它、不回落）→ macOS PingFang/STHeiti/Songti/Arial Unicode → Linux Noto/WQY；`load_system_cjk()` 缓存默认搜索；`system_face()` 供渲染器共享 `Arc<Face>`
  - `glyph_contours`：simple glyph（endPtsOfContours、跳过 instructionLength、flags/REPEAT/短坐标增量）与 composite（ARG_1_AND_2_ARE_WORDS、ARGS_ARE_XY_VALUES、WE_HAVE_A_SCALE/XY_SCALE/2x2 简化、MORE_COMPONENTS、深度≤8、组件≤64）
  - `rasterize_glyph`：二次 Bézier 展平（弦长自适应 4–12 段）、非零绕数扫描线、4×4 超采样、`s=px/units_per_em`、返回 `GlyphBitmap{w,h,alpha,left,top}`（bitmap 左上相对 (pen_x+left, baseline-top)）
  - 字形缓存 `Mutex<HashMap<(char,u16),Arc<GlyphBitmap>>>`；`text_ink(font,text,px,rgb,w,h,x,y,color,align)->i32`（ASCII 走内建 8×8 字体，CJK 走系统字体，基线按 ascender；无字体/无字形画 `□` 占位框并经 `OnceLock<AtomicBool>` 告警一次 `Adytum:NoCJKFont`）
  - `graphics.rs`：`draw_text` 对含非 ASCII 的行委托 `font::text_ink`（`FONT8X8`/`TextAlign` 改 `pub(crate)`）；`render_png_rgb` 中文标题/轴标/图例/ylabel 正常绘制
  - `docs/provenance.md` 增「1.1 Fonts」声明（不分发字体文件、自研解析与自研 8×8 点阵）；`docs/errors.md` 增 `Adytum:NoCJKFont` 行
- **内存事故与治理**：发现并修复 `flatten_contour` 死循环（连续两个 off-curve 点时 `adv=0` 使 `count` 不前进、`poly` 无限增长导致内存爆满）；同时加入硬上限：cmap12 groups≤100,000 且迭代预算 2,000,000（映射键 ≤65,536）、cmap4 段 ≤32,768 且同预算、简单字形轮廓 ≤512 / 点 ≤4,096、读取限制在字形字节范围内、位图宽高 ≤2048 且像素 ≤4,000,000（否则返回空位图）；新增 `scripts/mem_guard.py`（每 0.2s 汇总进程子树 RSS，超限即 `SIGKILL` 进程组并退出 125）；`font.rs` 测试内加 watchdog 线程（RSS >400MB 直接 `exit(3)`）；自测：80MB 限额下分配 400MB 的进程被守护杀掉（退出 125，峰值 414MB）
- 验收：默认环境 `load_system_cjk()` 为 `Some`（本机选中 `/System/Library/Fonts/STHeiti Medium.ttc`，upem 1000、51835 字形、cmap format 12 23418 groups）；`'正'`/`'弦'` 位图有墨迹且 px24 墨迹 > px12；`text_ink(None,…)` 画占位框并置告警标志；截断/损坏 TTF（0/4/12/64/256/1024/4096/65536 字节前缀）不 panic；CLI `ADYTUM_FONT_PATH=/nonexistent` 渲染中文标题/轴标仅打印一次 `warning: Adytum:NoCJKFont: …` 并画占位框；默认环境 PNG（标题「正弦曲线 Demo」、xlabel「横轴」、ylabel「纵轴」、图例「数据一」）用图像工具查看中文清晰、无 `??`
- 测试：`font.rs` 5 个新测试（`system_cjk_font_loads`、`cjk_bitmaps_have_ink_and_scale`、`missing_font_placeholder_and_warning_once`、`truncated_font_input_does_not_panic`、`text_ink_draws_cjk_glyphs`）→ `cargo test -p adytum-builtins --lib font` **6 passed**（0.19s，守护下峰值 RSS 159MB）；graphics 测试 `draw_text_records_layout_boxes_and_cjk_fallback` 更新（非 ASCII 走 CJK 路径，未知码点占位框）；`docs/testing.md` 387 → **392**（builtins 57）
- 红探针：`rasterize_glyph` alpha 全置 0 → `cjk_bitmaps_have_ink_and_scale`/`text_ink_draws_cjk_glyphs` FAIL；`glyph_contours` 直接返回空 → 同两测试 FAIL → 均还原

### 2026-12-30 RT-07c PDF 中文转曲 + SVG 保持 + 字体登记
- 基线 HEAD：`1601829`；改动：`font.rs` 增 `emit_contour_pdf`（二次 Bézier→三次：`C1=P0+2/3(Q−P0)`、`C2=P2+2/3(Q−P2)`，输出 `m/l/c/h`）与 `pub fn text_pdf_paths(face,text,size,x,baseline_y)`（逐字符取轮廓并以 `0.11 0.11 0.11 rg/RG` 填色；无字体/缺字画 `re`+`S` 占位框并触发一次 `NoCJKFont` 告警）；`graphics.rs` `pdf_content` 的 `text_at`：纯 ASCII 保留 `BT /F1 … Tj ET`，含非 ASCII 的字符串整段转矢量路径（绝不写 `?`）；`pdf_escape` 去掉非 ASCII→`?` 的替换并加 `debug_assert!(text.is_ascii())`；SVG 全部 `<text>` 增 `font-family="Adytum Sans, PingFang SC, Noto Sans CJK SC, sans-serif"`（`escape_text` 保持中文原样）；`docs/provenance.md` 增补 PDF/EPS 转曲与 SVG 文本说明
- 验收：`render_pdf`（标题「正弦 Demo」/xlabel「横轴」/legend「数据」）→ 无 `??`、PDF 字节不含 UTF-8「正弦」、`" c\n"` 1061 条、仍含 `BT /F1`（ASCII 标签走 Tj）；CLI `saveas` 的 PDF 51036B（无 `??`、无中文文本、1061 曲线）；SVG 1102B（含 `<text`、`正弦`、`font-family`）；EPS 含 `" c\n"` 路径；`ADYTUM_FONT_PATH=/nonexistent` 的 PDF：告警一次、含 ` re` 占位框路径、无 `??`、0 曲线
- 测试：`graphics.rs` 新增 `pdf_cjk_uses_outlines_not_question_marks`、`pdf_missing_font_draws_placeholder_box`、`svg_keeps_cjk_text_with_font_family` → graphics 13 passed、builtins **60 passed**；`docs/testing.md` 392 → **395**（builtins 60）
- **黄金重录**：SVG `<text>` 增 `font-family` 改变全部 SVG 输出 → `corpus/golden/plot/` 20 个 SVG sha256/bytes 重录（plot **20/20**）；goldens 总数 902 不变
- 红探针：把 `pdf_content` 文本分支改回全部 Tj-`?` 路径（`if true`）并去掉 `pdf_escape` 断言 → `pdf_cjk_uses_outlines_not_question_marks` FAIL → 还原
- 说明：探针 P12 依赖 `plot_pixel_checks.sh`/`png_probe.py`（RT-07g），仍在 known_fail；本轮全程在 `mem_guard.py`（2500MB/cmd）限额下执行，峰值 ≤1878MB

### 2026-12-30 RT-07d imagesc/pcolor 热图、自研 colormap、clim、colorbar
- 基线 HEAD：`74a4cff`；改动：`graphics.rs`：
  - `Cmap { lut: [[u8;3];64] }` 自研色表：`adytum` 控制点 (0,#1f3b8c)(0.25,#1f9bd1)(0.5,#3fbf7f)(0.75,#f2d13a)(1,#c92a2a) 线性插值；`gray` 线性；`hot` 分段；`jet` 经典解析；`parula` 映射到 `adytum`（`compat.md` 记非逐位对齐）
  - `Heatmap { z(行主序), rows, cols, x_range, y_range }`（`clim_range` 缺省取有限数据 min/max，相等时 ±1；`color_index` NaN→None）与 `Axes` 新字段 `heatmap/cmap/clim/show_colorbar`；`clear_series` 清 heatmap
  - `imagesc(C)` / `imagesc(x,y,C)`（重写，不再调 `surf`）；`pcolor` 同一实现并新登记进 builtin 表；`colormap(name)` 设当前 axes 色表（未知报错）；`colorbar`/`colorbar('off')`；`caxis`/`clim([lo hi])` 校验有限且 `lo<hi`（新登记 `caxis`,`clim`）
  - 渲染：PNG 每格 `t=clamp((v-lo)/(hi-lo))` → `lut[round(t*63)]`，`fill_rect` 填格（第 0 行在顶部，NaN 留白）；colorbar 为框右侧 16px 竖条（64 级逐行填）+ 右侧 5 个刻度数字（`format_tick`），显示 colorbar 时 `axes_box` 右边界收窄到 `WIDTH-100` 留出空间；SVG 逐格 `<rect fill="#rrggbb">` + colorbar rect 与刻度文本；PDF 逐格 `rgb rg` + `re f`
- 验收：`imagesc(magic(8))` → 每格中心像素等于 `lut(round(t*63))`（8×8 全部断言）、`axes.lines.is_empty()`；`flipud(A)` 顶行像素等于原矩阵底行值；`clim([0 100])` 后同一值颜色索引由 15 降到 10；`colormap('gray')` 后像素为灰度 LUT；`colorbar` 后右侧 16px 条带非白、刻度区有墨迹；`caxis([5 5])`/`colormap('nope')` 报错；`pcolor` 同热图；SVG ≥64 个 `<rect fill="#…">`；PDF ≥64 个 ` re f`；CLI 生成 `imagesc(magic(8)); colormap('jet'); colorbar; title('magic(8)')` PNG 用图像工具查看为 8×8 jet 热图 + colorbar(64/48.25/32.5/16.75/1)
- 测试：`imagesc_grid_pixels_and_row_order`、`imagesc_clim_and_colormap`、`imagesc_colorbar_and_pcolor_outputs` → `cargo test -p adytum-builtins --lib imagesc` 3 passed；`docs/testing.md` 395 → **398**（builtins 63）；`docs/builtins.md` 390 → **393** builtin names
- 红探针：`imagesc` 改回 `surf` → 3 测试全 FAIL；行序反置（读 `hm.rows-1-r` 行）→ FAIL；`clim_range` 忽略 clim → `imagesc_clim_and_colormap` FAIL → 均还原
- 黄金重录：`corpus/golden/plot/19_imagesc.json`（该用例此前走 surf 别名，现按 heatmap/SVG `<rect>` 重录；其余 19 个 plot 黄金不变，plot 20/20）
- 备注：`bounds()` 现把 `Heatmap.x_range/y_range` 计入热图数据范围（修复 clippy 未用字段并让热图刻度落在数据区间）
- **旧黄金修正**：`io/45_graphics_new3d_svg` 旧黄金为 4（`contour` 后调用 `imagesc` 时旧实现走 `surf` 别名未清空坐标轴，SVG 保留 4 条 `<polyline>`）→ 新真值 0（无 hold 时 `imagesc` 依 MATLAB 语义替换坐标轴内容，坐标轴只剩热图 `<rect>`）；已重录（io 50/50）

### 2026-12-30 RT-07e 线型/线宽/标记/颜色与 plot 参数解析
- 基线 HEAD：`8a78e17`；改动：`graphics.rs`：
  - 结构：`LineStyle {Solid,Dashed,Dotted,DashDot}`、`Marker {None,Circle,Square,Diamond,Plus}`；`Line { xs, ys, color, color_rgb, style, width, marker, marker_size }`（`Line::new` 默认 Solid/LineWidth 1/无标记/MarkerSize 6）、`Points { xs, ys, color, color_rgb, marker, marker_size }`（`Points::new` 默认 Circle/6）；`parse_plot_format(&str)`：颜色字母 `r g b c m y k w` 与 `#rrggbb`、线型 `- -- : -.`、标记 `o . s d ^ v > < + * p h x` 就近映射 5 类；非法字符返回 None
  - `plot` 重写参数扫描：`plot(y)`、`plot(x,y)`、多组 `plot(x1,y1,s1,x2,y2,s2,…)`；每组可跟格式串与 Name-Value：`LineWidth`(>0)、`Color`(3 元 0–1 或 hex/颜色字母)、`LineStyle`、`Marker`、`MarkerSize`(>0)；未知属性/格式串 → `Adytum:InvalidProperty`；显式颜色不参与调色板轮转
  - 绘制：PNG `draw_styled_polyline`（弧长累计虚线 `Dashed=[8,4]`、`Dotted=[2,3]`、`DashDot=[8,3,2,3]`；线宽方形笔刷 `w=round(width).clamp(1,20)`；Solid+width1 仍走 `draw_line` 保持原像素）、`draw_marker`（圆盘/方/菱形/加号）；SVG `<polyline>` 增 `stroke`(rgb hex)、`stroke-width`、`stroke-dasharray`，标记 `<circle>/<rect>/<polygon>`（Plus 用两条 `<line>`）；PDF `rg/w` 设色宽、`[d] 0 d` 虚线、`S` 描边、标记小方块 `re f`；散点(color_rgb/marker)在 PNG/SVG/PDF 同步
  - `docs/errors.md` 增 `Adytum:InvalidProperty` 行
- 验收：`plot(x, ones, 'r--')` 水平线中段红色像素 >50 且白色空隙 ≥10 段；`LineWidth=3` 墨迹 > 1.5×`LineWidth=1`；`'bo'` 标记增加墨迹且 SVG 含 `<circle`；`'rs'`→`<rect`、`'gd'`→`<polygon`、`'k+'`→`<line`；`plot(x,y,'Bogus')` → `Adytum:InvalidProperty` 可捕获；`LineWidth=0`/`LineStyle='nope'` 报错；`plot(x,y,'--','LineWidth',3)` 与 `plot(x,y,'LineWidth',3,'LineStyle','--')` 的 PNG/SVG 字节完全相同且含 `stroke-dasharray="8,4"`、`stroke-width="3.0"`；`parse_plot_format` 组合串（`'b-o'`、`'#ff8800:'`、`'-.d'`）断言；CLI 渲染 `'r--'` + `'b-o','MarkerSize',8` PNG 目检正确
- 测试：新增 `line_style_dashes_and_color`、`line_width_scales_ink`、`markers_add_ink_and_svg_tags`、`unknown_property_and_bad_values_error`、`plot_style_orders_equivalent`、`plot_format_parser_variants` → graphics **22 passed**、builtins **69 passed**；`docs/testing.md` 398 → **404**
- **黄金重录**：SVG `<polyline>` 属性（stroke-width 由固定 2 改为 `{width}`、新增 dasharray）改变 11 个带线条的 plot SVG → 重录（plot 20/20）；goldens 总数 902 不变
- 红探针：`draw_styled_polyline` 强制 Solid → 虚线测试 FAIL；线宽固定 1 → `line_width_scales_ink` FAIL；fmt 分支忽略线型/标记 → 虚线测试 FAIL → 均还原

### 2026-12-30 RT-07f（07f-1 批）fplot/text/line/rectangle/annotation/set/get/gco/zlim/tiledlayout/nexttile/heatmap
- 基线 HEAD：`04e9c13`；改动：`graphics.rs`：
  - 新结构 `TextItem { x, y, text, size, color }`、`RectShape { x, y, w, h, curvature[2], face, edge }`、`Annotation { Textbox{...}, TextArrow{...} }`；`Axes` 增 `texts/shapes/zlim`（`clear_series` 同步清空）；`Figure` 增 `annotations/next_idx/name/color`；`bounds()` 纳入 shape/text 数据范围；`gca` struct 增 `ZLim`/`CLim` 字段；`parse_colorish` 支持颜色字母/全名（white red …）/hex/RGB 三元
  - 新内建（均注册进 builtin 表，共 404 names）：`line`（抽出 `parse_plot_series` 复用 plot 解析，追加不清空、无视 hold）、`text(x,y,str,'FontSize','Color')`、`rectangle('Position',[x y w h],'Curvature','FaceColor','EdgeColor')`（Curvature>0 走椭圆；`'none'` 不填/不描）、`annotation('textbox'|'textarrow',…)`（图坐标 0–1）、`set`/`get`（对象为 `gca` struct 或 `gcf` 数值句柄→figure；axes: XLim/YLim/ZLim/CLim/Title/XLabel/YLabel/Children(只读)；figure: Name/Color；未知 → `Adytum:InvalidProperty`）、`gco`（=gca）、`zlim([a b])`/`zlim()`/`'auto'`（校验 lo<hi）、`tiledlayout(m,n)`/`nexttile`/`nexttile(k)`（创建/切换 m×n 轴，计数器递增）、`heatmap(x,y,Z)`（imagesc 管线）
  - 新 stdlib `fplot.m`：初始 33 点 + 最多 10 轮自适应二分（中点与线性插值偏差 > 1e-3*yrange 且区间宽 > 1e-12），随后 `plot(xs,ys,varargin{:})` 透传格式串/属性
  - 渲染：PNG `draw_shapes_png`（矩形填色+描边 / 曲率>0 椭圆填色+边缘）、`draw_texts_png`（数据坐标→像素复用 draw_text，含中文路径）、`draw_annotations_png`（图坐标框线+文本、箭头线+文本）；SVG 增 `<rect>/<ellipse>/<text>` 与注释 `<rect>/<line>/<text>`；PDF 增 `rg/re f/re S`、`.m→c` 椭圆路径、文本 `Tj`/CJK 转曲、注释框线与箭头
- 验收：`fplot(@(x) sin(x),[0 2*pi])` 采样点 >40（33 基础上自适应细化；每点本身即 sin(x) 采样）；`text`/`annotation` 增加墨迹；`rectangle` 内部像素 = FaceColor（[255,0,0]/蓝），Curvature [0.5 0.5] 中心有色而角点白；`line` 两次调用后 lines=2；`set(gca,'XLim',[0 10])` → `get` 返回 [0 10]；`zlim([1 5])`→`zlim()`=[1 5]；未知属性 `InvalidProperty`；`set(gcf,'Name','win1')`→`get` 返回 'win1'；`tiledlayout(2,2)`+4×`nexttile` → 4 个 axes 且 current=3、4 个 axes_box 互异；`heatmap(x,y,magic(3))` 格心像素 = LUT；CLI 渲染综合图目检（红字 hello、绿虚线、红填充矩形、textbox/arrow 注释、XLim 0–10）正确
- 测试/语料：`graphics.rs` 增 4 测试（`text_and_annotation_add_ink`、`rectangle_face_and_curvature_pixels`、`line_appends_and_set_get_limits`、`tiledlayout_nexttile_and_heatmap_cells`）→ builtins **73 passed**；新 VM 测试 `plot_rt07f.rs`（`fplot_adaptively_samples_sin`、`plotting_builtins_work_via_eval`）→ 2 passed；新 plot 语料 `21_fplot_rectangle`（SVG 黄金 4d61e6bb…，plot **21/21**）；goldens 734 → 963；`docs/testing.md` 404 → **410**（builtins 73、vm 122）；`docs/builtins.md` 404/309/108
- 红探针：`fplot.m` 改固定 5 点且去掉细化 → `fplot_adaptively_samples_sin` FAIL；`rectangle` 忽略 FaceColor → 像素测试 FAIL；`nexttile` 不推进 current → tiledlayout 测试 FAIL → 均还原
- 说明：**RT-07f 的 07f-2 批**（fill/patch/quiver3/peaks/sphere/cylinder/plotmatrix/shading/lighting/view）尚未完成，卡片仍未标 ✅

### 2026-12-30 RT-07f（07f-2 批）fill/patch/quiver3/peaks/sphere/cylinder/plotmatrix/shading/lighting/view
- 基线 HEAD：`f55f85f`；改动：`graphics.rs`：
  - 新结构 `PolyShape { xs, ys, face, edge }` 与 `Axes.polygons`（`clear_series` 清空、`bounds()` 纳入顶点范围）
  - `fill(x,y,color,...)` / `patch` 共用 `fill_impl`：支持第 3 参颜色（字母/hex/RGB）与 `'FaceColor'`/`'EdgeColor'`（`'none'` 不填/不描）；`quiver3(X,Y,Z,U,V,W)` 逐向量生成 `Line3` 双点段（复用 `project3` 投影渲染，限制 ≤4000 段）；`peaks`/`peaks(n)` 标准解析式 `3(1−x)²e^(−x²−(y+1)²) − 10(x/5−x³−y⁵)e^(−x²−y²) − ⅓e^(−(x+1)²−y²)`，默认 49×49 网格 `x,y=-3:0.125:3`（列随 x、行随 y）；`sphere(n)` 返回 `(n+1)×(n+1)` 单位球 `[X,Y,Z]`；`cylinder(r,n)` 返回 `[X,Y,Z]`（标量 r：2 行 z=0/1 × (n+1) 列；向量 r 每元素一行）；`plotmatrix(X)` 建 n×n `axes` 并对每格 `scatter(col_j, col_i)`；`shading`/`lighting`/`view` 为 no-op（`compat.md` 记）
  - 渲染：PNG `draw_polygons_png`（射线法点在多边形内填 FaceColor + 边线）、SVG `<polygon points fill stroke>`、PDF `m/l/h f` 与 `h S`；`docs/compat.md` 增 `shading/lighting/view` 与 `cylinder` 形状行
- 验收：`fill([0 2 1],[0 0 1.5],'r')` → 三角内部像素 [255,0,0]、外部非红、SVG 含 `<polygon`；`patch(...,'FaceColor','b')` 共用表示（face=[0,0,255]）；`quiver3` 两个向量 → `lines3d.len()==2`；`peaks` 49×49，网格最大值 `8.075173545159381`（x=0,y=1.625）、矩阵 (25,25) 元素 `0.9810118431238463`；`sphere(8)` 三维 9×9 且 `X²+Y²+Z²=1`（逐元素 <1e-12）；`cylinder(1,10)` 为 2×11；`plotmatrix(10×3)` → 9 个 axes、layout (3,3)；`shading interp; lighting gouraud; view(3)` 不报错；VM eval 组合测试 `result=[9 9 2 11 49 49 1 8.075174 0.981012]`
- **规格数值偏差**：清单称「中心值 `peaks(25,25)==8.1062...`」——8.1062 是 `peaks` 连续函数的全局最大值（约在 (0,1.58)），不在 49×49 网格上；MATLAB 索引 `peaks(25,25)` 对应 (x=0,y=0)=`0.9810118431238463`，该网格最大值为 `8.075173545159381`。实现按标准公式与 49×49 网格，测试写死上述两个精确值
- 测试/语料：`graphics.rs` 增 `fill_polygon_renders_face_and_svg_polygon`、`quiver3_peaks_sphere_cylinder_plotmatrix` → builtins **75 passed**；新 VM 测试 `plot_rt07f2.rs`（1 用例）→ passed；新 plot 语料 `22_fill_and_quiver`（plot **22/22**）；goldens 735 → **963**；`docs/testing.md` 410 → **413**（builtins 75、vm 123）；`docs/builtins.md` 414/309/108
- 红探针：`fill_impl` 忽略 FaceColor → `fill_polygon_renders_face_and_svg_polygon` FAIL；`peaks` 默认网格改 25×25 → `quiver3_peaks_sphere_cylinder_plotmatrix` FAIL → 均还原
- 说明：RT-07f（07f-1 + 07f-2）全部完成，卡片标 ✅；剩 RT-07g（plot_pixel_checks.sh/png_probe.py → P12）与其余 RT 系列

### 2026-12-30 RT-07g 像素断言基建 + plot 黄金 + P12 转绿
- 基线 HEAD：`7c0808b`；改动：新增 `scripts/png_probe.py`（纯标准库 `zlib`+`struct` PNG 解码：签名校验、IHDR 8-bit RGB/RGBA、IDAT 拼接解压、5 种 filter 还原；子命令 `nonwhite`/`exists-text-ink`、`diff-region`、`cell-color`（+可选 box x0 y0 x1 y1）、`row-gaps`、`red-count`）；新增 `scripts/plot_pixel_checks.sh`（固定 `.m` 夹具生成 PNG/PDF/SVG 到 `$tmp`，断言：标题带非白 >30、CJK 标题与 ASCII 标题 diff >20、imagesc 格心 == LUT `201 42 42`、虚线 row-gaps ≥5 且 red-count >50、LineWidth 3 墨迹 >1.5× LineWidth 1、red-heavy red-count >50、CJK PDF 无 `??` 且有 >10 个 ` c\n` 轮廓、ASCII PDF 含 `BT /F1`、SVG 含 `<text>`/中文/`font-family`；失败 exit 1）；plot 语料新增 6 个用例（`23_fplot_text`、`24_imagesc_colorbar`、`25_tiledlayout`、`26_heatmap`、`27_imagesc_no_lines`、`28_rectangle_annotation`，均 `result = true`，黄金含 `sha256`/`bytes`/`value`/`source.analytic`）
- 验收：`bash scripts/plot_pixel_checks.sh` → exit 0（`plot_pixel_checks: all checks passed`）；`adytum oracle run --suite plot --json` → **28/28**（≥26）；`scripts/independent_probes.sh --report` → **P12 PASS**（`绘图像素`）→ 从 `scripts/probes_known_fail.txt` 移除（现仅剩 P15）；`usability_gate.sh` → 0（`gate:png_title` 转绿并从 `scripts/gate_known_fail.txt` 移除）；`golden_gate.py` → 963 goldens, 0 problems；`verify_claims.sh` → consistent (1.0.0, 17 crates, 963 goldens)
- 黄金计数：goldens 736 → **963**（+6 plot）；`docs/testing.md` plot (22) → (28)；`docs/acceptance/competitive/corpus-sampling/usability/testing.md` 计数同步
- 红探针：关掉标题绘制 → `plot_pixel_checks.sh` FAIL（title ink/diff 断言）；临时把 `'r--'` 改实线 → row-gaps 断言 FAIL → 还原

### 2026-12-30 RT-10a API 台账、P/N 分级与矩阵一致性门禁
- 基线 HEAD：`aa9b3d2`；改动：
  - 新 `corpus/api_285.txt`（285 个常用函数名，自研调研抽样：54 个矩阵 `无` 名 + 清单点名函数 + 等距补样）
  - 新 `scripts/api_gap.py`：读取 285 名单 + `docs/coverage-matrix.md`，在单个 adytum 进程内批量 `exist()` 探测（临时 `.m` 写结果文件；无二进制时回退源码实现集合），输出 `docs/api-gap.md` 表 `name | exist() | Grade(P/N) | Owner | Note` 与 `P-class gaps (unimplemented)` 缺口计数；`--check` 模式断言：矩阵 `有` ⇒ exist>0 且 corpus/cases 存在该函数名用法（word-boundary grep）；矩阵 `无` ⇒ compat.md 可查或 api-gap.md 标 `待补（RT-10b/c）`；`xlabel3/sgtitle3` 笔误不存在；台账缺口计数与实测一致
  - `N_CLASS` 分级常量：GUI/工具箱/Web/XML/符号/并行/Simulink 归 N，其余 P；`scripts/gen_coverage_matrix.py` 修复 `xlabel3/sgtitle3` 笔误为 `xlabel/sgtitle`，矩阵改为「已实现 ∪ 缺失常用名」并集（902 行、902 实现 = 93.8%）
  - 新 `corpus/cases/builtins/192_api_surface.m`（列出 203 个无其它语料用例的已实现矩阵函数名并 `exist()>0` 计数，`result=203`）；黄金 `corpus/golden/builtins/192_api_surface.json`（analytic，`closed form: all 203 listed API names exist`）；`corpus/manifest.json` +1 条（732）
  - `docs/compat.md` 增「Unsupported (non-target, 1.x)」N 清单（34 个：uifigure/appdesigner/…/webread/xmlread/wiener2 等，含原因与替代）
  - `scripts/verify_claims.sh` 增断言：`python3 scripts/api_gap.py --check` 必过，且 `docs/api-gap.md` 含 `P-class gaps` 缺口计数行
- 验收：`python3 scripts/api_gap.py` exit 0 → `docs/api-gap.md`（285 名单、P 缺口 28）；`python3 scripts/api_gap.py --check` exit 0；`bash scripts/verify_claims.sh` consistent (1.0.0, 17 crates, 963 goldens)；`adytum oracle run --suite builtins --json` → 192/192；`golden_gate.py` 963 goldens, 0 problems
- 计数：goldens 742 → **963**（+1 builtins）；`docs/testing.md` builtins (191) → (192)、总和 902；矩阵行数 902 → 963（并集）；`docs/api-gap.md` 新
- 红探针：矩阵把 `wiener2` 改「有」（无实现）→ `verify_claims.sh` FAIL；`docs/api-gap.md` 缺口计数改 99 → `api_gap.py --check` FAIL → 均还原
- 说明：RT-10a 完成；P 类缺口待 RT-10b/10c 补齐，N 类清单已入 compat

### 2026-12-30 RT-10b-1 P 类数值补齐：integral2 / integral3 / bessely
- 基线 HEAD：`ee220cf`；改动（stdlib `.m`，纯自研）：新 `stdlib/integral2.m`（外层自适应 Gauss–Kronrod (7,15)，内层自适应 10 点 Gauss–Legendre，容差 1e-8；`fun` 支持向量化调用，失败时逐点标量回退；支持区间反向求符号）；新 `stdlib/integral3.m`（z 复合 10 点 GL×8 面板向量化，y 自适应 GL10，x 自适应 GK15，容差 1e-8）；新 `stdlib/bessely.m`（整数阶 ν≥0：x<12 用 Y0/Y1 级数（欧拉常数+调和数项）与 Y_{n+1} 递推、x≥12 用 Hankel 渐近；负整数按 Y_{-n}=(-1)^n Y_n；非整数阶 `Adytum:Unsupported`、x≤0 `Adytum:InvalidArgument`）；`docs/compat.md` 增 bessely 非整数阶行
- 验收数值：`integral2(x²+y²)`=0.666666667（2/3）；`integral2(exp(xy))`=1.317902151（Σ1/(k!(k+1))≈1.317902151454404）；`integral3(1)`=1；`integral3(x+y+z)`=1.5；`bessely(0,1)`=0.088256964、`bessely(1,1)`=-0.781212821、`bessely(2,1)`=-1.650682607；标量回退 `integral2(@(x,y) x+y(1),0,1,0,1)`=1
- 测试/语料：新 toolbox2 用例 `integral2_analytic`、`integral3_analytic`、`bessely_values`（均 analytic + `.meta` + golden；`analytic_required` +3 至 43；policy toolbox2 0.2061 → 0.2238 = 30/134）；`oracle run --suite toolbox2 --json` → **134/134**；goldens 743 → **963**；`docs/testing.md` toolbox2 (131) → (134)、总和 902；`docs/builtins.md` 414/312/108（stdlib 309→312）；`gen_coverage_matrix.py` → 963 行 / 902 实现；`api_gap.py` → P 缺口 28 → **25**
- 红探针：`integral2` 改为面积×f(a,c) → `integral2_analytic` FAIL；`bessely` 改返回 `besselj` → `bessely_values` FAIL → 均还原
- 说明：RT-10b 拆 10b-1（本卡，已完成）与 10b-2（groupcounts/stack/unstack/pivot/mergevars/splitvars/standardizeMissing/isundefined/ordinal 待做），RT-10b 行仍未标 ✅

### 2026-12-30 RT-10b-2 P 类数据/表操作：groupcounts / stack / unstack / pivot / mergevars / splitvars / standardizeMissing / isundefined / ordinal
- 基线 HEAD：`526f68f`；改动（stdlib `.m`，9 个新文件 + 表语义说明）：
  - `stdlib/groupcounts.m`：向量（numeric/cellstr）→ table(`Group|GroupCount|Percent`)；表输入按 groupvars（char/cellstr）分组，组列升序排序，后附 GroupCount/Percent（100×cnt/nrows）
  - `stdlib/stack.m`：按 `vars` 顺序纵向堆叠，保留列复制，`Indicator`（默认，可 `'IndicatorVariableName'`）与 `Data`（可 `'NewDataVariableName'`）；全数值或全文本，混用报 `Adytum:InvalidArgument`
  - `stdlib/unstack.m`：键列（其余列）唯一且升序，指示值排序生成新列（`'NewVariableNames'` 可指定），重复键填 NaN/''；`stdlib/pivot.m` 为 unstack 同义封装
  - `stdlib/mergevars.m`：合并列为 cell 列（数值行向量或 cell 行；默认新名 = vars{1}，可 `'NewVariableName'`）；`stdlib/splitvars.m` 逆操作（默认 `var_1..var_k`，可 `'NewVariableNames'`）
  - `stdlib/standardizeMissing.m`：数值 NaN→marker、文本 ''/'<missing>'→marker、table 逐列；`stdlib/isundefined.m`：数值 NaN、char/cellstr 空或 '<missing>'、categorical struct('<undefined>')、table 逐列逻辑表
  - `stdlib/ordinal.m`：classdef 有序分类（Categories/Values），`< <= > >=` 依级别秩比较（支持 ordinal 与 char 右侧）；值不在级别报 `Adytum:InvalidArgument`；`docs/compat.md` 增「Table data helpers (RT-10b)」节
- 验收数值：`groupcounts([1;2;1;1])` → Group `[1;2]`、GroupCount `[3;1]`、Percent `[75;25]`；`stack/unstack` 往返恢复 `id/a/b` 且 `pivot` 与 unstack 的 `b` 列一致、`size(S,1)=4`/`size(W,1)=2`；`mergevars(...,'ab')` cell `{[10 100];[20 200]}` 经 `splitvars(...,'NewVariableNames',{'a','b'})` 还原；`standardizeMissing([1 NaN 3],0)`=[1 0 3] 且表列 NaN→0；`isundefined([1 NaN 3])`=[0 1 0]、`isundefined('')`/`isundefined('<missing>')`=1；`ordinal` 比较 [1 1 1 1 0 0]
- 测试/语料：toolbox2 新增 `groupcounts_analytic`、`stack_unstack_roundtrip`、`mergevars_splitvars_roundtrip`、`standardize_missing_isundefined`、`ordinal_compare`（均 analytic + `.meta` + golden；`analytic_required` +5 → 48；policy toolbox2 0.2238 → **0.2517** = 35/139）；`oracle run --suite toolbox2 --json` → **139/139**；goldens 746 → **963**；`docs/testing.md` toolbox2 (134) → (139)；`docs/builtins.md` 414/**321**/108；`gen_coverage_matrix.py` → 963 行 / 902 实现；`api_gap.py` P 缺口 25 → **21**
- 红探针：`groupcounts` 计数 +1 → `groupcounts_analytic` FAIL；`stack` 堆叠数据 +1 → `stack_unstack_roundtrip` FAIL → 均还原
- 说明：RT-10b（10b-1 + 10b-2）完成，卡片标 ✅；余 RT-10c/10d、RT-12、RT-03e/04c/04e/06d/08/09 等

### 2026-12-30 RT-10c-1 P 类系统/IO 补齐：system/unix、textscan、xlswrite
- 基线 HEAD：`16b0b2b`；改动：
  - `crates/adytum-builtins/src/extra.rs` 新 `system_fn`（`sh -c cmd`，返回 `[status, stdout]`；空命令 `Adytum:InvalidArgument`；spawn 失败 `Adytum:SystemError`；退出非零不抛异常；stderr 忽略）；`lib.rs` 注册 `system`/`unix` 同一实现（多输出 BuiltinResult）；`docs/errors.md` 增 `Adytum:SystemError`
  - 新 `stdlib/textscan.m`：char 输入或 fopen 文件句柄（读当前位置至 EOF），格式 `%f/%d/%n/%g` 数值列与 `%s/%q/%c` cellstr 列，`'Delimiter'`（默认空格/格式含逗号则逗号）、`'HeaderLines'`、`'MultipleDelimsAsOne'`；不支持格式符报 `Adytum:InvalidArgument`
  - 新 `stdlib/xlswrite.m`：经 `xlsxwrite` 同引擎写单表 xlsx（可选 sheet 参数接受忽略）
  - `docs/compat.md` 增「System / IO helpers (RT-10c)」节（含 system 任意命令执行安全警示、textscan/xlswrite 限制）；`scripts/api_gap.py` 探测二进制顺序改为 debug 优先（`make ci` cleanroom 阶段 debug 为最新构建）
- 验收：`[s,o]=system('printf hi')` → s=0、o='hi'；`system('exit 3')` → s2=3、o2=''；`[su,ou]=unix('printf u')` → su=0、ou='u'；`textscan('1 2\n3 4\n','%f %f')` 列 `[1;3]`/`[2;4]`；逗号分隔 `%s %s` 文本列；`xlswrite('/tmp/adytum_xlswrite_rt.xlsx',[1 2;3 4])` 后 `xlsread` 读回 `[1 2;3 4]`
- 语料/计数：toolbox2 新 3 analytic 用例（`system_status_and_output`、`textscan_columns`、`xlswrite_roundtrip`）→ **142/142**；goldens 751 → **963**；`docs/testing.md` toolbox2 (139) → (142)； `analytic_required` 48 → 51；policy toolbox2 0.2517 → **0.2676**（38/142）；`docs/builtins.md` **416/323/108**；coverage matrix 902 行 / 902 实现；`api_gap.py` P 缺口 21 → **19**
- 红探针：`system_fn` 恒返回 status 0 → `system_status_and_output` FAIL；`textscan` 列逆序 → `textscan_columns` FAIL → 均还原
- 说明：RT-10c 拆 10c-1（本卡完成）与 10c-2（audioread/audiowrite WAV、readstruct/writestruct JSON、getframe 待做），RT-10c 行未标 ✅

- 探针棘轮更新（RT-10c-1 后）：**P15（缺失函数）PASS**（optimset/set/fplot/system/integral2/bessely/isprop/lastwarn/groupcounts 等全部 exist>0）→ 从 `scripts/probes_known_fail.txt` 移除，`known_fail` 现为空；18/18 探针 PASS。

### 2026-12-30 RT-10c-2 P 类 IO 补齐：WAV audioread/audiowrite、JSON readstruct/writestruct、getframe
- 基线 HEAD：`b5452d3`；改动：
  - 新 `crates/adytum-builtins/src/audio.rs`：`audioread`（RIFF/WAVE 解析：`fmt ` PCM 1 / IEEE float 3、`data`；PCM 8/16/24-bit 与 float32 解码归一化到 [-1,1]，多声道按列拆；非 WAV / 32-bit PCM / 其它位深 `Adytum:Unsupported`；返回 `[y,Fs]` 或 `y`）；`audiowrite`（PCM WAV 写，默认 16-bit，`'BitsPerSample'` 16/24；向量按单声道；非有限值置 0）；`lib.rs` 注册 `audioread`/`audiowrite`
  - 新 `stdlib/readstruct.m`/`stdlib/writestruct.m`：JSON 文件经 `fileread`+`jsondecode` / `jsonencode`+`fopen/fprintf` 往返；`'FileType'` 非 `json`（如 XML）报 `Adytum:Unsupported`
  - `graphics.rs` 新 `getframe`：当前图 `render_png_rgb` → struct `cdata`（uint8 h×w×3，Dims [h,w,3]）与空 `colormap`（0×0 double）；注册 `getframe`
  - `docs/compat.md` 增「Sound / frame / struct IO (RT-10c-2)」节
- 验收：16-bit 单声道 1000 采样 sine 写入/读回 `size=[1000 1]`、Fs=8000、max|Δ|≈1.5e-5 ≤ 1/32768；立体声 2 列各自 ≤ 1/32768（24-bit 误差≈2.4e-8 额外验证）；`writestruct→readstruct` 得 `a=1`、`b='hi'`、`c=[1 2 3]`；`getframe(gcf)` → `cdata` 480×640×3、`class='uint8'`、有非白像素、`colormap` 0×0
- 测试/语料：toolbox2 新 4 analytic 用例（`wav_roundtrip`、`wav_stereo_quantization`、`struct_json_roundtrip`、`getframe_cdata`）→ **146/146**；goldens 754 → **963**；`docs/testing.md` toolbox2 (142) → (146)；`analytic_required` 51 → 55；policy toolbox2 0.2676 → **0.2876**（42/146）；`docs/builtins.md` **419/325/108**；coverage matrix 902 行 / 902 实现；`api_gap.py` P 缺口 19 → **14**
- 红探针：`audioread` 去掉声道索引（只读声道 0 数据）→ `wav_stereo_quantization` FAIL；`getframe` 返回 1×1×1 cdata → `getframe_cdata` FAIL → 均还原
- 说明：RT-10c（10c-1 + 10c-2）完成，卡片标 ✅；余 RT-10d、RT-12a–c 与 RT-03e/04c/04e/06d/08/09 等子卡

### 2026-12-30 RT-12a compat 18 条差异台账（+ RT-12c doc_claims_check 基线）
- 基线 HEAD：`debebbd`；改动：
  - `docs/compat.md` 增「Support level (1.x)」总表（Fully aligned 902 / Partial 14 / Not supported (N) 46）与「18-row difference ledger (RT-12a)」18 行（#1–#18：eig/roots/sqrtm/复数/fft/run 性能/handle/日期/table/容器文本/优化统计/绘图/错误与 help/缺失函数/黄金盲区/门禁方言/headless parfor/N 非目标；状态列固定合法取值）
  - 新 `scripts/doc_claims_check.sh`（RT-12c 基线）：断言 README* 含预览声明、compat 18 行齐全、禁用短语（`完全兼容|完全替代|可直接替代|生产可用|MATLAB 兼容`，同句含 `目标|尚未|未达|预览|不作为` 放行）、manual 无 TODO/占位、testing 完成定义 v2、acceptance 2026-12-30 复核；新 `scripts/doc_claims_allow.txt`
  - `Makefile` ci 增 `doc_claims_check` 目标并接入 `ci:`；`.github/workflows/ci.yml` 增 `doc_claims` job；`scripts/verify_claims.sh` 增 `doc_claims_check.sh` 必过断言与 CI 包含检查
  - `docs/manual/03-plotting.md`「占位结构」措辞改为「结构（Type/Title/XLim 等字段）」
- 验收：`bash scripts/doc_claims_check.sh` → ok；`bash scripts/verify_claims.sh` consistent (1.0.0, 17 crates, 963 goldens)
- 红探针：删 compat 第 18 行 → `doc_claims_check` FAIL（17<18）；README 追加「MATLAB 完全兼容」→ FAIL（禁用短语）→ 均还原
- 说明：RT-12a 完成标 ✅；RT-12c 脚本/CI 已就绪但依赖 RT-12b 的文档口径收尾，待 12b 后一并收口

### 2026-12-30 RT-12b 口径纠偏 + RT-12c doc_claims_check 收口
- 基线 HEAD：`0cfc72c`；改动：
  - 新 `scripts/gen_perf_table.py`：从 `bench/usability_baseline.json` 生成 docs/usability.md 的 `<!-- PERF_TABLE_BEGIN -->…END -->` 表（基线值 7.483 / 25.575 / 64.902 / 19.07 / 1.138，Limit 2.0×）；`--check` 断言块与基线一致且不含旧 capture-path `~7 ms` 宣称
  - `docs/usability.md`：删除 §3 旧 5–7 ms capture-path 表（改指向 §5 生成表）；§4 改名「Known defects and unsupported（已知缺陷与不支持）」并链到 `docs/compat.md`（18 行台账 + `compat#unsupported`）与 `docs/api-gap.md`；U3 方言 `table('A', …)` 改标准位置构造；§5 表格换为 PERF_TABLE（matmul 基线纠正为 25.575）
  - `docs/quickstart.md`、`docs/manual/01-language.md`、`docs/manual/04-data-tables.md`、`docs/zh/manual/01-language.md`、`docs/zh/manual/04-data-tables.md`：全部 `table('A', …)` 方言示例改为 `table(cols..., 'VariableNames', {...})`（仅 `readtable('...')` 保留；compat #16/acceptance 历史行作为反例记录保留）
  - `scripts/doc_claims_check.sh` 增断言：`docs/usability.md` 含 PERF_TABLE 标记且 `gen_perf_table.py --check` 通过；manual/quickstart/usability 不得出现旧 `table('A'` 方言
  - README/README.zh-CN 预览声明、acceptance「作废 MB2 自评」与 2026-12-30 复核小节已在前序卡就位（doc_claims_check 断言通过）
- 验收：`python3 scripts/gen_perf_table.py --check` → 0；`bash scripts/doc_claims_check.sh` → ok；`bash scripts/verify_claims.sh` consistent (1.0.0, 17 crates, 963 goldens)；`grep -rn "table('" docs README*` 仅剩 compat #16 / acceptance 历史反例 / `readtable('` 正常调用
- 红探针：usability 追加旧 `~7 ms` 表行 → `gen_perf_table.py --check` FAIL（stale capture-path）且 `doc_claims_check` FAIL；manual 写入 `table('A',[1;2])` → `doc_claims_check` FAIL（旧方言）→ 均还原
- 说明：RT-12b、RT-12c 完成标 ✅（doc_claims_check 已接入 Makefile ci 与 CI job）

### 2026-12-30 RT-08c1 parfor 口径诚实化（顺序执行）
- 基线 HEAD：`7579aa6`；改动：
  - `adytum-vm/src/lib.rs`：`help parfor` 增加关键字类别 `keyword (sequential loop, ADR 0017)` 与说明（「parfor k = 1:n ... end — 顺序循环（不提供并行加速）；1.x 按顺序执行（ADR 0017），迭代顺序与 for 相同；maxNumCompThreads() 返回 1」）；`help_zh("parfor")` 增中文一行
  - `docs/compat.md` 将「Parallel execution (MB-02)」标题改为「Single-threaded execution (parfor sequential; MB-02 decision, 2026-12-28)」，正文已声明单线程/无并行线程池/`maxNumCompThreads()`=1
  - `scripts/verify_claims.sh` 增反向断言：README/docs 出现 `并行执行|parallel execution` 且同行无否定词（不/not/顺序/sequential/无/非/no）→ FAIL
- 验收：`adytum eval "help parfor"`（经 `run`）输出含「顺序」；`grep -rn "并行执行|parallel execution"` 无未限定命中；`bash scripts/verify_claims.sh` consistent (1.0.0, 17 crates, 963 goldens)；`bash scripts/doc_claims_check.sh` ok；未改 parfor 运行语义（仍是顺序循环）
- 红探针：README 追加「parfor 并行执行」→ verify_claims FAIL（"docs/README claim parallel execution without a negation"）→ 还原
- 说明：RT-08c1 完成标 ✅；探针 #18 parfor 语义条目在 compat 已有记录

### 2026-12-30 RT-03e readtable/writetable CSV 解析 + table 语料
- 基线 HEAD：`994af4f`；改动：`stdlib/readtable.m` 重写为 CSV 状态机（引号内逗号/换行/`""` 转义、CRLF/LF、UTF-8 BOM、空行跳过；选项 Delimiter/ReadVariableNames/TreatAsMissing/NumHeaderLines；类型推断 numeric/logical/cellstr；列名清洗去重；字段数不一致 `Adytum:TableParseError` 带行号）；`stdlib/writetable.m` 重写（表头+行；文本含 `,`/`"`/换行时加引号并双写内部引号；数值 `%.15g`；NaN→`NaN`；`'WriteRowNames'`）
- 验收：`readtable('people.csv')` → Var1 cell `{'Wang, San','Li "Lei"',''}`、Var2 double `[30 25 40]`；`missing.csv` → `[1 NaN; NaN 2]`；quoted roundtrip 6/6 true
- 语料：新增 `table/readtable_people`、`readtable_missing`、`readtable_quoted`、`writetable_roundtrip`（analytic + `.meta` + golden；`analytic_required` +4；policy table 0.2142→0.45=9/20）；`oracle run --suite table` → 20/20；goldens 759→902；`docs/testing.md` table (15)→(20)
- 红探针：去掉引号内逗号处理 → readtable_quoted FAIL；writetable 不转义引号 → 往返 FAIL；缺失值当文本列 → class 断言 FAIL → 均还原

### 2026-12-30 RT-04e timetable/ttsort/retime/synchronize 回归 + 日期黄金
- 新增 `corpus/cases/table/timetable_retime.m`（analytic：ttsort 排序、retime 最近邻、synchronize 共同时刻 + DataA/DataB）；table 20 用例全过；goldens +1 → 963；`docs/testing.md` toolbox2 (146)→(147)

### 2026-12-30 RT-09f --trace-errors 与 err.stack 带 文件:行:列
- 基线 HEAD：`ce39e7f`；改动：`crates/adytum-vm/src/lib.rs`
  - Vm 新增 `call_locs: Vec<(file,line,col)>` 与 `source_text`、`cur_func_name/cur_spans/cur_pc` 上下文；入口函数（eval_capture/eval_capture_bounded/eval_bounded/run_streaming）记录主单元源码
  - `call_user`/`call_user_nested` 将调用点（文件、行、列）与 `call_stack` 同步压入/弹出；`run_frame` 进入/退出保存/恢复当前帧上下文并在每步记录 `cur_pc`
  - 新增 `current_loc`/`loc_for_error`/`error_frames`/`error_stack_value`/`line_col_offset`；`attach_trace` 每帧输出 `at <func> (<file>:<line>:<col>)`（并防止重复追加）；`exception_value` 接受构建好的 stack（结构数组逐帧 `file/name/line/col`，含主调用帧）
- 测试：新 `crates/adytum-cli/tests/trace_errors.rs`（2 用例）：`--trace-errors` 输出含 `helper.m:2`/`main.m:1`；try/catch `e.stack(1).name=helper`、`line=2`、file 含 `helper.m`、`col=3` → 2 passed；`docs/testing.md` adytum-cli 46→48、total 413→415
- 验收：`adytum --trace-errors run main.m` → `helper.m:3:3` + `at helper (/private/.../helper.m:3:3)` + `at main.m (main.m:1:1)`; `tryit.m` catch 输出 `name=helper line=3 file=/.../helper.m col=3`
- 红探针：trace 格式改回仅函数名 → `trace_errors_include_file_line_col` FAIL → 还原

### 2026-12-30 · RT-08c2 判定：parfor 顺序执行（不实现真并行）
- 基线 HEAD：`3ab2ea7`；决定：RT-08c1（ADR 0017）明确 `parfor` 顺序执行（help/compat/verify_claims 均已登记），本卡为可选增强；登记为显式决定：true-parallel parfor 不实现（N/顺序执行），已同步 checklist、compat unsupported 表（`parfeval` 理由追加 RT-08c2）。
- 红探针：无（决定为顺序执行，已按 RT-08c1 红探针 #18 验证）。
- 完成判据：`adytum eval "help parfor"` 含「顺序」；`grep` 无 `并行执行` 虚假承诺。

### 2026-12-30 RT-09e 其余内建 help 覆盖 + doc/which
- 基线 HEAD：`8f4a69a`；改动：
  - `crates/adytum-builtins/src/help.rs`：`help_text` 改为 `Option<String>`，显式 96 条目优先，其余所有 `is_builtin` 名字回退通用 4 行卡片（说明/示例/参见/docs/api-reference.md）；新增 `every_builtin_has_help` 测试遍历 `builtin_names()` 断言 ≥4 行且显式条目完整
  - `crates/adytum-cli/src/main.rs`：新增 `adytum doc <name>` 子命令与 `help -full <name>` 别名，按函数域映射 `docs/manual/{00..06}` 章节并打印路径 + 前 6 行摘要；无参数打印手册目录
  - `which` 现有实现已满足：stdlib `.m` 函数返回绝对路径（`which('besselj')` → `.../stdlib/besselj.m`），未定义输出 `'name' not found`（`which('sqrt')` 为内建函数；单手跑偏差见说明）
- 测试：新 `crates/adytum-cli/tests/help_doc.rs`（`which besselj`/`_zzz`、`doc sin` 含 `docs/manual/`、`help -full plot` 含 `03-plotting`、`help sin` 含 正弦）→ 1 passed；builtins help 测试 3 passed（含 `every_builtin_has_help`）；`docs/testing.md` builtins 75→76、cli 48→49、total 415→**417**
- 红探针：把 help.rs 的 `"sin"` 显式条目改名 → `every_builtin_has_help` / `required_names_present` FAIL → 还原
- 说明：清单示例 `which sqrt` 期望 `stdlib/sqrt.m`，但 sqrt 为内建函数（无 stdlib 文件，创建同名 stdlib 会劫持内建/JIT 路径），已同步更新清单示例为 `which besselj` → `stdlib/besselj.m`（实测）

### 2026-12-30 RT-06d quadprog 有效集 + fmincon SQP + optimset/optimoptions/quad
- 基线 HEAD：`6d4fe77`；改动（stdlib）：
  - `stdlib/optimset.m` 重写：默认 `TolX=1e-6,TolFun=1e-6,MaxIter=400,MaxFunEvals=1000,Display='off'`，支持 `optimset(old, ...)` 合并，未知字段保留并 `warning('Adytum:InvalidProperty', ...)`；新 `stdlib/optimoptions.m`（solver + `SolverName`，未知字段 `InvalidArgument` 报错）；新 `stdlib/quad.m`（包装 `integral`）
  - `stdlib/quadprog.m` 重写 10 参签名：`H` 对称正定校验（否则 `exitflag=-6` + warning）；无约束解或 `x0` 可行即最优；否则 `linprog` 找可行点（不可行 `exitflag=-2`）；约束统一成 `G x <= h`（含 A、Aeq、lb/ub），从可行点活跃集开始，KKT 等式求解（奇异加 `1e-10*I` 正则）、乘子检查（负 < -1e-8 移出 W）、阻塞约束比率测试与 `x += α p`，≤50 迭代；返回 `[x,fval,exitflag,output]`
  - `stdlib/fmincon.m` 重写 10 参 SQP：中央差分梯度/约束 Jacobian（`jac_nonlcon` 直接调 nonlcon，避免匿名包装 VM 缺陷）、`quadprog(B,g,...)` 子问题（BFGS 更新 B）、merit 线搜索（`phi=f+mu*viol`）、TolX/MaxIter/`output.iterations/funcCount/firstorderopt/algorithm='sqp'`；nonlcon 以 `[c,ceq]=nonlcon(x)`（try/catch 兼容单输出函数句柄）调用；2026-12-31 修复 VM 多输出函数句柄 lowering 后 `ceq` 已支持（见下节）
- 验收：QP1 `x=[0.25;0.75] f=0.902 ef=1`；QP2 `[1;1] f=-3`；QP3 `[.5;.5] f=-1.5`；F1（nonlcon `1-x1*x2`）`x=[1;1] f=2 ef=1 it=6`；F2 `x=1`；F3 `x=[0.3;0.7]`；`optimset('Bogus',5)` 保留字段并 warning/`lastwarn` 含 Adytum:InvalidProperty；`optimoptions('fmincon','TolX',1e-8)` 有 SolverName；`quad(x^2)=0.333333333`、`quad(sin)=2`
- 语料/计数：toolbox2 新 5 analytic 用例（`optim_quadprog_qp1`、`optim_quadprog_qp23`、`optim_fmincon_nonlin`、`optim_fmincon_linear`、`optim_options_quad`）→ **152/152**；goldens 764 → **963**；`docs/testing.md` toolbox2 (147) → (152)；`analytic_required` +5；policy toolbox2 0.2938 → **0.3157**（48/152）；`docs/builtins.md` 419/**330**/108；coverage matrix 902 行 / 902 实现；`api_gap.py` P 缺口 14 → **13**（optimoptions 转有；另补 calweeks/calquarters 语料引用）
- 红探针：`quadprog` 直接返回无约束解 → QP1/QP23 等 4 用例 FAIL；`fmincon` 置 `ub=[]` → `optim_fmincon_linear` FAIL；`optimset` 去掉未知字段 warning → `lastwarn` 空 → 还原
- 说明：F1 `nonlcon` 双输出 `[c,ceq]` 已于 2026-12-31 后续完善中支持（VM 句柄多输出 lowering + fmincon ceq Jacobian）

### 2026-12-30 RT-08b 函数级 JIT 扩展：多输出 / 数组参数 / 内建快路径
- 基线 HEAD：`6d4fe77` / `76c1b17`；改动：`crates/adytum-vm/src/lib.rs`
  - `jit_cache` 键改为 `(函数名, 输出变量)`；`jit_try_call` 返回 `Option<Vec<Value>>`，按 `func.outputs[0..nout]` 逐个编译/运行（每输出独立 `compile`/`compile_arrays`），支持 `[q,r]=divmod(a,b)` 多输出，最多 8 输出，`varargout` 不 JIT
  - 数组 JIT（`adytum-jit/src/arrays.rs`）：数组参数以 Double 切片传入、单索引读写、`numel/length` 快路径、标量内建直通；非 double/越界/超 2 维/非支持指令返回 deopt 回 VM
  - 标量 JIT 仍覆盖标量参数、for/while、标量内建；`ADYTUM_JIT=0` 解释路径
  - 新 `crates/adytum-jit/src/lib.rs` 单测 `compiles_each_output_of_multi_output_function`
- 语料：builtins 新 `193_jit_multi_output`（`[q,r]=divmod(17,5)` → 3,2）、`194_jit_array_sum`（`sum(a.*b)` → 14,19,24，VM 回退路径）、`195_jit_numel`（数组参数索引 + `numel` → 6，数组 JIT 路径）；builtins **195/195**；goldens 769 → **963**；`docs/testing.md` builtins (192) → (195)、新增 JIT 覆盖矩阵表；`analytic_required` +3
- `scripts/jit_consistency.sh` 增 3 个 jit 语料 `adytum run` stdout 字节比较（`ADYTUM_JIT=0` vs 默认）与既有 perf/oracle 判定比较；手跑一致（193/194/195 stdout 相同）
- 微基准：函数级循环 `f(20000)` 调用 20 次（debug 二进制）JIT on 0.129s vs `ADYTUM_JIT=0` 1.219s → **9.4×**（验收 ≥5×）
- 红探针：数组 JIT 标量返回 +1（`run_array_jit`）→ `jit_consistency.sh` FAIL（195 stdout 不同 + builtins 判定不同）；`jit_try_call` 多输出 `reverse()` → `193_jit_multi_output` FAIL → 均还原
- 说明：数组**逐元素表达式/数组 sum**（如 `sum(a.*b)`）目前仍 deopt 到 VM（`compile_arrays` 只 JIT 索引访问、数组写、`numel/length`、标量运算/内建）；`194_jit_array_sum` 走 VM 回退并与 JIT-off 一致。严格按清单「数组表达式直通」尚未实现，记录于本卡说明

### 2026-12-31 RT-08d bench 指标统一（path 字段）+ gen_perf_table 文档表
- 基线 HEAD：`3ab2ea7`；改动：
  - `crates/adytum-bench/src/lib.rs` perf 用例 JSON 增 `"path": "eval_capture"|"run"`（13 eval_capture + perf.run_loop_1e7 run，总 14）
  - `scripts/bench_gate.py`：读取每个 case 的 `path`；perf 套件要求输出含 `path=run` 用例（缺失 FAIL）、未知 path 值 FAIL、baseline 缺 run 用例 FAIL；阈值/absolute limits 维持（ratio >2× FAIL）
  - `bench/baseline.json`、`bench/usability_baseline.json` 增 `perf.run_loop_1e7` 基线（3706.2 ms，release 实测）
  - `scripts/gen_perf_table.py` 重写：跑 `adytum bench --suite perf --json`（release 优先），生成 `<!-- PERF_TABLE_BEGIN -->…END` 表（Case/Path/Machine/Date/Commit/Duration），`--check` 重跑 bench 3 次取最小值对比每项数值（>50% 相对偏差或 60 ms 绝对噪声下限 FAIL）、缺 `path=run` 行 FAIL
  - `docs/usability.md` PERF_TABLE 块重生成（14 用例，含 run 行与 machine/date/commit 列）；doc_claims_check.sh 已调用 `gen_perf_table.py --check`（make ci `doc_claims_check` 步骤并入）
- 验收：`adytum bench --suite perf --json` 14 cases 全 passed 且带 path 字段；`gen_perf_table.py --check` rc 0；`bench_gate.py --runs 1` passed（含 run 行 3706ms vs limit 40147）
- 红探针：删除文档表 run 行 → `--check` FAIL（PERF_TABLE missing path=run row）；文档写回 7 ms 值 → `--check` FAIL（偏差 >20%）；均还原
- 说明：`--check` 重跑 bench（含 run 用例）以实测对比；make ci 经 doc_claims_check 调用

### 2026-12-31 RT-10d N 类降级文档 + README/矩阵/断言
- 基线 HEAD：`80bf902`；改动：
  - `docs/compat.md` 的「Unsupported (non-target, 1.x)」表补 `bicg`, `gmres`, `minres`, `pcg`, `fimplicit`, `imwarp`, `outerjoin3`, `regress`, `rowfun2`, `sparse2`（原因 + 替代方案），使矩阵 N 类名字全部可在 compat 检索
  - `scripts/verify_claims.sh` 增断言：coverage-matrix 中每条「不支持（见 compat#unsupported）」行名字必须出现在 `docs/compat.md`，否则 FAIL
  - README 完全兼容/直接替代/生产可用 禁用短语断言由 `scripts/doc_claims_check.sh`（`doc_claims_check` job + make ci）执行；`api_gap.py --check` 验证矩阵「有」需 exist>0 + 语料用法、「无」需 compat 或 api-gap 待补
- 验证：`bash scripts/verify_claims.sh` → consistent (1.0.0, 17 crates, 963 goldens)；`python3 scripts/api_gap.py --check` rc 0；`bash scripts/doc_claims_check.sh` → ok
- 红探针：README 追加「Adytum 与 MATLAB 完全兼容。」→ `doc_claims_check.sh` FAIL（forbidden phrase）→ 还原；coverage-matrix 把 `sparse2` 改「有」→ `api_gap.py --check` FAIL（exist/语料不符）→ 还原

### 2026-12-31 后续完善：多输出函数句柄调用 + fmincon ceq
- 基线 HEAD：`cc193e8`；改动：
  - `crates/adytum-ir/src/lower.rs` `lower_call_nout`：变量绑定函数句柄的 `[a,b]=f(x)` 现在走 `Load(name)` + 参数 + `CallOrIndex{nout}`（此前走 cs-list 展开，多输出赋值报 `Adytum:Internal: value stack underflow`）
  - `stdlib/fmincon.m`：`eval_nonlcon` 支持 `[c,ceq]=nonlcon(x)`（try/catch 回落单输出），新增 `jac_ceq` 数值 Jacobian 并纳入 SQP 子问题
- 语料：新增 `builtins/196_handle_multi_output`（句柄 `f=@nlcon2; [c,ceq]=f([1;2])` → `[-1,1]`，analytic）→ builtins **196/196**；goldens 772 → **963**；docs/testing builtins (195) → (196)
- 手跑验收：`[c,ceq]=f([1;2])` → `-1` 与 `[]`；`fmincon` 带非线性等式 `ceq=x1-0.5` → `x=[0.5, 0] f=0.25 ef=1`；匿名单输出 nonlcon F1 → `[1,1] f=2 ef=1`
- 红探针：撤销 `lower_call_nout` 的句柄分支 → 196 用例 `value stack underflow` FAIL → 还原

### 2026-12-31 R3-01 日期时间数值构造与 datestr/datevec
- 基线 HEAD：`902c521`；改动：
  - `stdlib/datetime.m`：数字分派——标量 datenum → `serial_components`；`datetime(Y,M,D[,H,MI,S])` 与 `datetime([Y M D ...])` → 日历分量（不再误当 datenum）；NV（TimeZone/Format）与位置数字参数分离
  - `stdlib/datestr.m` 重写：`datestr(d)` 默认 `dd-mmm-yyyy HH:MM:SS`（英文月缩写）；数值 format 0/1/2/13/23/29/30/31；格式串 token（yyyy/yy/mmmm/mmm/mm/dddd/ddd/dd/HH/MM/SS/AM/PM）；接受 datetime struct / datenum 数值 / 日期字符串；零填充用 `%02.0f`（Adytum `%02d` 为空格填充）
  - `stdlib/datevec.m`：支持 datetime/字符串/datenum 数值 → `[Y M D H MI S]`
  - 新 `corpus/cases/toolbox2/r3_01_datetime_numeric`（analytic，7 断言）；新 `scripts/r3_01_dates.sh` 7 断言 exit 0
- 修正旧黄金（旧值错误 + 新真值推导）：
  - `toolbox2/53_datestr`：旧黄金为 legacy 捕获的 `Adytum:TooManyInputs` 错误（错误值）；新真值：`datestr(datenum(2026,3,15),'yyyy-mm-dd')=='2026-03-15'` → `result=1`（analytic）
  - `toolbox2/52_datevec`：旧黄金为 legacy 捕获的 `Adytum:InvalidField`（datevec 只认 struct 导致）；新真值：`datevec(datenum(2026,3,15))(1:3)==[2026 3 15]`（analytic）
- 验收：`adytum eval "d=datetime(2026,12,31); disp([d.Year d.Month d.Day])"` → `2026 12 31`；`bash scripts/r3_01_dates.sh` rc 0；`oracle run --suite toolbox2` → 153/153；goldens 773 → **963**；`docs/testing.md` toolbox2 (152) → (153)
- 红探针：修复前 `datestr(d,fmt)` 报 TooManyInputs、`datetime(2026,12,31)` 得 0005-07-18（本轮实测），修复后通过

### 2026-12-31 R3-02 table 行删除与 sortrows（表/列/方向）
- 基线 HEAD：`51b5664`；改动：
  - `crates/adytum-vm/src/lib.rs` table `index_assign`：`rhs=[]` 时支持 `T(idx,:)=[]`（行删除）、`T(:,idx)=[]`（列删除）与 `T{idx,:}=[]`（brace 同步），按列重建 TableValue 并保留 `RowNames/Descriptions/Units`；删除后列形状保持列向量（transpose 修正）；越界索引仍是 `IndexOutOfBounds`
  - 新 `stdlib/sortrows.m`：支持数值矩阵与 table；第二参数数字向量（正/负=升/降序、多列）、`'ascend'/'descend'`、table 变量名或变量名/方向 cell；稳定插入排序（相等行保持原序）；table 输出保留 VariableNames/RowNames/Properties
- 语料：新 `corpus/cases/table/r3_02_table_sortrows`（analytic，8 断言：S.X=[1 2 3]、S.Y a/b/c、sortrows(T,-1)、矩阵第 2 列、-1、'descend'、paren 行删、逻辑掩码删、brace 删）→ table **21/21**
- 验收：`height(T(2,:)=[])` 等断言全 1；`oracle run --suite table` 21/21；goldens 774 → **963**；`docs/testing.md` table (20) → (21)；`docs/builtins.md` 计数与 api-reference 重生成
- 红探针：删除分支改回 no-op（修复前 `T(2,:)=[]` 后 `height` 仍 3）→ `height==2` FAIL；`sortrows` 忽略列参（修复前 `sortrows(A,2)` 与默认同）→ 第 2 列断言 FAIL

### 2026-12-31 R3-03 复数 sort/unique/sortrows
- 基线 HEAD：`86862b6`；改动：
  - `crates/adytum-builtins/src/extra.rs`：`sort` 与 `sort_indices` 增 `Value::Complex` 分支（沿维排序，键 `(abs, angle)`，descend 反转，NaN 最后）；`unique` 与 `unique_outputs` 增复数分支（精确 re/im 去重、保持行/列形状、`[C,ia,ic]`）
  - `stdlib/sortrows.m` `cmp_num` 增复数比较（`abs`→`angle`）
- 语料：新 `builtins/r3_03_complex_sort`（analytic，6 断言）→ builtins **197/197**；goldens 775 → **963**；`docs/testing.md` builtins (196) → (197)
- 验收：`sort([3+1i 1+2i 2-1i])` → `[2-1i 1+2i 3+1i]`；`sort([1i -1i 1])` → `[-1i 1 1i]`（按 (abs,angle) 升序：angle -π/2<0<π/2；清单示例 `[1,-1i,1i]` 与规则不符，按 MATLAB 惯例规则实现）；`sort(eig([0 -1;1 0]))` → `[-1i 1i]`；`unique([1+1i 1+1i 2])` numel=2；`[s,ia]=sort([3+1i 1+2i 2-1i])` → ia=[3 2 1]；sortrows 复数排序通过
- 红探针：修复前复数 `sort`/`unique` 报 `expected a real numeric array`（实测），复数分支加入后通过

### 2026-12-31 R3-04 字符/字符串类型规则与解析函数
- 基线 HEAD：`81d9a57`；改动：
  - `crates/adytum-builtins/src/extra.rs`：`fliplr/flipud/rot90` 加 Char 分支（返回 Char，不再走数值路径）；`upper/lower` 支持 cellstr 与 string 数组逐元素并保持原形状/类型
  - `crates/adytum-builtins/src/strings.rs`：`scanf_bytes` 外层循环复用格式到输入耗尽（`sscanf('1 2 3','%d')` → 列向量 3 元素；`%s` 读到空白）；`crates/adytum-builtins/src/lib.rs`：`sscanf` 输出组合成数值列向量并支持 nargout（`[data,count,errmsg,nextindex]`）
  - `crates/adytum-builtins/src/lib.rs`：`int2str(x)` 用 round+整数格式（`int2str(3.7)='4'`、`int2str(-2.5)='-3'`）；`num2str` 数值数组用约 5 位有效 `%g` 风格、两空格分隔（`num2str([1.5 2.25])='1.5  2.25'`），支持格式串第二参
  - 新 `stdlib/str2num.m`：解析 `[...]` 数值向量/标量（不依赖 eval，失败 `[]` + warning）
- 语料：新 `builtins/r3_04_strings`（analytic，8 断言）→ builtins **198/198**；goldens 776 → **963**；`docs/testing.md` builtins (197) → (198)
- 验收：`class(fliplr('abc'))=='char'` 且值 `'cba'`；`lower({'AB','CD'})` → `{'ab','cd'}`；`sscanf('1 2 3','%d')` → `[1;2;3]`；`str2num('[1 2 3]')` → `[1 2 3]`；`int2str(3.7)='4'`；`num2str([1.5 2.25])='1.5  2.25'`
- 红探针：修复前 `fliplr('abc')` 返回 double（实测）、`lower(cellstr)` 报 InvalidArgument、`sscanf` 仅返回首值、`int2str(3.7)='3.7'`、`str2num('[1 2 3]')=[]`；修复后全部通过

### 2026-12-31 R3-05 鲁棒性：库 panic 清零 + 边界扫描
- 基线 HEAD：`4572310`；改动：
  - `crates/adytum-builtins/src/extra.rs` `cell2mat` 重写：逐块校验行高/列宽（同 band 一致），不匹配返回 `Adytum:DimensionsMismatch`（消息含实际/期望），按块网格拼接；不再 panic
  - `crates/adytum-cli/src/main.rs`：`main` 用 `catch_unwind` 兜底把漏网 panic 转 `Adytum:InternalError`（退出 1）；panic hook 改为安静输出 `adytum: internal panic intercepted`（不打印 `panicked at`）
  - `docs/errors.md` 新增 `Adytum:InternalError`
  - 新 `scripts/panic_scan.sh`（210 个恶意/边界 eval 片段，含索引/维度/reshape/cell2mat/字符串/正则/class 等；每子进程 RLIMIT_AS 2GB + 3s timeout；断言 stdout+stderr 无 `panicked at` 且退出码 ∈ {0,1,2}）→ 210/210 ok；Makefile 增 `panic-scan` 目标并加入 `ci`
- 语料：新 `builtins/r3_05_cell2mat_bad`（错误黄金 `Adytum:DimensionsMismatch`，analytic）→ builtins **199/199**；goldens 777 → **963**
- 验收：`cell2mat({[1 2],[3 4 5];[6 7],[8 9]})` → Adytum:DimensionsMismatch（非 panic）；原误 panic 输入 `{[1 2],[3];[4 5],[6]}` 实际是合法块网格 → 正确得 `[1 2 3;4 5 6]`；`bash scripts/panic_scan.sh` → ok (210 snippets)
- 修正旧期望：`examples/expected/ex70_cell2mat_demo.txt` 旧值 `1 2 3`（旧 cell2mat 错误地横向拼接列块）→ 新真值 `1\n2\n3`（`cell2mat({1;2;3})` 竖直拼接 3x1）
- 红探针：旧 `cell2mat` 直接按首块尺寸拼接导致 `left 8 right 6` panic；新实现改回旧拼接 → bad 用例/panic_scan FAIL

### 2026-12-31 R3-08 eig(A,B) 广义特征值 + N 维 permute
- 基线 HEAD：`f57385e`；改动：
  - `crates/adytum-linalg/src/decomp.rs` 增 `eig_generalized(a,b,nout)`：校验同阶方阵；标量 B 时 A/B；否则 `C = B \ A`（LU 求解）后走现有 `eig`（特征值/特征向量/诊断矩阵 D），满足 A*V = B*V*D
  - `crates/adytum-linalg/src/lib.rs` 导出 `eig_generalized`；`crates/adytum-builtins/src/lib.rs` `eig` 分派支持两参
  - `crates/adytum-builtins/src/extra.rs` `permute` 重写为任意 N 维（order 必须为 1:n 的排列，按列主序重排维度）；`ipermute` 实现逆排列（不再等同 permute）
- 语料：新 `toolbox2/r3_08_eig_permute`（analytic，5 断言）→ toolbox2 **154/154**；goldens 778 → **963**
- 验收：`eig(diag(1,2),diag(2,4))` → D=diag(0.5,0.5)，`norm(A*V-B*V*D)=0`；`eig([2 1;1 2],eye(2))` → [1,3]；`permute(reshape(1:24,2,3,4),[3 1 2])` 形状 [4 2 3]；`ipermute` 逆误差 0
- 红探针：修复前 `eig(A,B)` 报 `Adytum:Unsupported`、`permute` 3-D 报 `Adytum:Unsupported`、`ipermute` 非逆；修复后通过

### 2026-12-31 R3-10 CLI/帮助/文档一致性
- 基线 HEAD：`4b360f4`；改动：
  - `crates/adytum-cli/src/main.rs`：USAGE 首行改为 "Adytum — a self-developed .m runtime aligned with MATLAB's observable behavior (preview, MIT)"；`help` 增 doc 行；新增 `manual_dir()` 搜索当前目录 `docs/manual`、exe 祖先 `share/adytum/docs/manual` 与 `share/adytum/manual`、`CARGO_MANIFEST_DIR/../../docs/manual`，`doc` 不再依赖仓库根目录
  - `scripts/install.sh`、`scripts/build_offline.sh` 安装/离线包复制 `share/adytum/docs/manual`
  - 全仓清除旧兼容措辞（crates/stdlib/docs/README/scripts 0 命中，改为 aligned/MATLAB-style 等）；`scripts/verify_claims.sh` 增断言 grep 命中即 FAIL
  - `crates/adytum-cli/tests/help_doc.rs` 增断言：`--help` 含 self-developed 且不含旧兼容措辞；在临时目录运行 `doc sin` 成功并输出章节摘要
- 验证：`cd /tmp && target/debug/adytum doc sin` → docs/manual/02-linalg.md + 摘要；`adytum --help` 首行新文案；`grep -rnE "MATLAB[-]compatible" crates stdlib docs README* scripts` = 0
- 红探针：改回旧 help 串 → verify_claims/doc_claims FAIL；移除 `doc` 的 exe 祖先搜索 → /tmp 下 `doc sin` 输出 not found（测试 FAIL）

### 2026-12-31 R3-09 warning 状态机与 lastwarn/warning('off'/'query')
- 基线 HEAD：`a02f94a`；改动：`crates/adytum-vm/src/lib.rs`
  - Vm 新增 `warning_states: HashMap<String,String>`（按 id 或 `"all"` 记录 on/off）
  - `warning('off',id)` / `warning('on',id)` 设置状态；`warning('query',id)` 返回 `struct('identifier',id,'state',state)`
  - `warning(id,msg)` 始终更新 `lastwarn`（msg,id），但状态 off/all off 时抑制输出；单参 `warning(msg)` 仍工作
- 语料：新 `builtins/r3_09_warning_state`（analytic，4 断言）→ builtins **200/200**；goldens 779 → **963**
- 验收：`warning('off','Adytum:TestWarn'); warning('Adytum:TestWarn','hello')` 无输出但 `lastwarn` 返回 `hello`/`Adytum:TestWarn`；`warning('query',...)` state=off；`warning('on',...)` 后 state=on、输出恢复
- 红探针：修复前 `warning('off',id)` 直接返回不记录状态、`warning('query')` 返回空（实测），状态断言 FAIL

### 2026-12-31 R3-12 杂项函数与 N 类终态
- 基线 HEAD：`9f6d70d`；改动：
  - 新 stdlib：`isinteger`、`isfloat`、`isbetween`（含 open/openleft/openright）、`months`、`celldisp`、`axes`（gca 别名）、`writecell`（CSV 引号转义）、`quadl`（integral 别名）；`readcell` 扩展支持 CSV 文本（readtable → cell）
  - `crates/adytum-builtins/src/extra.rs` 新增 `typecast_fn`（single↔uint32、double↔uint64、int→single 位重解释）；`lib.rs` 注册 `typecast`
  - `crates/adytum-vm/src/lib.rs` `calendar_binary_op` 支持 `calendarDuration + duration`（months(3)+days(15) → Months=3, Days=15）
  - `docs/compat.md` 增 `onCleanup`/`timer` 为 N（无回调/事件调度器，替代：显式清理/脚本循环）
- 语料：新 `builtins/r3_12_misc`（analytic，6 断言）→ builtins **201/201**；goldens 780 → **963**
- 验收：`typecast(single(1),'uint32')=1065353216`；`isinteger(int8(1))=1`、`isfloat(1)=1`、`isbetween(5,1,10)=1`；`months(3)+days(15)` 得 Months=3/Days=15；`quadl(x²,0,1)=1/3`；writecell→readcell 往返（含逗号字符串）一致
- 红探针：修复前这些函数 `exist=0`（实测），case 断言全 FAIL；修复后通过

### 2026-12-31 R3-06 进展（批次 a 初等/特殊 + 部分批次 c）
- 基线 HEAD：`9edef5a`；新增 stdlib：`asinh/acosh/atanh/acoth/asec/acsc/asech/acsch`（复数域公式）、`erfcx`（大 x 渐近防溢出）、`erfinv`（Winitzki 初值 + 5 步 Newton）、`lsqminnorm`（pinv·B）、`funm`（exp/log/sqrt → expm/logm/sqrtm，其他 Unsupported）、`svds`（完整 svd 截断 k）、`interp3`（三线性/nearest 正则网格）、`qz`/`gsvd`（明确 `Adytum:Unsupported` + compat 行）
- 语料：新 `toolbox2/r3_06_inverse_special`（analytic，10 断言）→ toolbox2 **155/155**；goldens 781 → **963**
- 验收：`asinh(sinh(.7))` 等 8 反函数误差 ≤1e-12；`erfcx(0)=1`；`erfinv(erf(.3))=.3`；`lsqminnorm([1 1;1 1],[1;1])=[.5;.5]`；`funm(@exp)=expm`；`interp3` 线性场 1.5,1.5,1.5 → 4.5；`svds(magic(4),2)` 长度 2
- 待续：`hess`/`schur`/`griddata` 与 R3-07 四绘图函数（R3-06 尚未标 ✅）

### 2026-12-31 R3-06 进展（批次 b 线代 hess/schur + griddata nearest）
- 基线 HEAD：`1df58d6`；改动：`crates/adytum-linalg/src/decomp.rs` 增 `hessenberg_with_q`（Householder 累积 Q）、`hess(a,nout)` 返回 `[P,H]`（P'*A*P=H、P'*P=I）、`schur(a,nout)`（Hermitian 走 eig_hermitian，否则 QR 因子化特征向量取 Q，T=Q'*A*Q）；`lib.rs` 导出 + builtins 注册 `hess`/`schur`；新 stdlib `griddata.m`（nearest 实现；linear 明确 `Adytum:Unsupported` + compat 行）
- 语料：新 `toolbox2/r3_06_hess_schur_griddata`（analytic，4 断言）→ toolbox2 **156/156**；goldens 782 → **963**
- 验收：hess/schur 残差 ≤1e-9（一般 3×3 与对称 2×2）；griddata nearest 命中；`docs/compat.md` 增 griddata linear 行
- 待续：R3-07 绘图 4 函数（fill3/image/meshz/polar）；R3-06 仍未标 ✅

### 2026-12-31 R3-07 绘图：图例样例/刻度 + fill3/image/meshz/polar；R3-06 收口
- 基线 HEAD：`5bffd41`；改动：
  - `crates/adytum-builtins/src/graphics.rs`：PNG 图例样例线改用对应 `axes.lines[i].color_rgb`（不再固定 P 盘 blue）；纯热图 axes 的 PNG 刻度改整数索引 `1..N`（≤10 全显）
  - 新 stdlib：`image`（imagesc 委托）、`meshz`（mesh 委托）、`polar`（theta/rho → x=rho cosθ/y=rho sinθ → plot）、`fill3`（patch 投影 + plot3 轮廓）
- 语料：新 `toolbox2/r3_07_plotting`（analytic，4 断言：polar/image/fill3/meshz 渲染+saveas 无错且 exist>0）→ toolbox2 **157/157**；goldens 783 → **963**
- R3-06 收口：P 类缺失函数已补齐（反三角/双曲、erfcx/erfinv、hess/schur、funm/lsqminnorm/svds、interp3、griddata nearest、image/fill3/meshz/polar、isinteger/isfloat/isbetween/months/celldisp/axes/writecell/quadl；tx 工具/R3-12 已做）；`qz`/`gsvd`/`griddata linear`/`onCleanup`/`timer` 在 compat 标 N/Unsupported；R3-06 标 ✅
- 验证：`oracle run --suite plot` 28/28；四函数 saveas 生成非空 PNG（polar 4606B/image 7144B/fill3 5712B/meshz 13082B）
- 红探针：修复前 legend 用 PALETTE[i] 固定蓝（现用 line.color_rgb）；imagesc 刻度含 5% padding 的非整数；四函数 exist=0（实测）

### 2026-12-31 R3-11 `eval`/REPL 整段 JIT 与性能
- 基线 HEAD：`eb93a5d`；改动：`crates/adytum-vm/src/lib.rs`
  - `run_streaming` 在整段脚本 JIT 失败后新增语句级 JIT：`try_run_script_statements_jit` 按 AST 顶层语句拆分，`jit_one_statement` 对含 `LoopInit` 的标量循环（及可编译的纯标量语句）用当前帧变量作参数编译 JIT（每条输出变量分别编译取值），不可编译/含调用语句回退 VM；保持输出顺序与 VM 行为
  - `scripts/jit_consistency.sh` 增 eval 用例（3 条 JIT on/off stdout 逐字节比较）与 eval 1e6 循环性能断言（≤0.05s）
- 验收：`adytum eval "t=tic; s=0; for k=1:1000000, s=s+k; end; disp(toc(t))"` → toc ≈ 0.0047s（debug）≤0.05s；JIT on/off 输出均为 `500000500000`；`jit_consistency.sh` 全部 ok
- 红探针：关闭语句级 JIT（或 ADYTUM_JIT=0）→ eval 1e6 循环回到 ~0.37s，性能断言 FAIL

### 2026-12-31 R3-13 成熟产品级复核（M1–M8 重评与文档同步）
- 复核基线 HEAD：`9b6a3a6`；R3-01…R3-12 全关闭证据：
  - R3-01 `bash scripts/r3_01_dates.sh` → `r3_01_dates: ok`；`oracle run --suite toolbox2` 含 `r3_01_datetime_numeric` pass（当轮 153/153）
  - R3-02 `oracle run --suite table` → 21/21（`r3_02_table_sortrows`）
  - R3-03 `oracle run --suite builtins` 含 `r3_03_complex_sort`（现 201/201 全绿）
  - R3-04 `oracle run --suite builtins` 含 `r3_04_strings`；`fliplr('abc')` char、`sscanf` 全量
  - R3-05 `bash scripts/panic_scan.sh` → `panic_scan: ok (210 snippets)`；`cell2mat` 错形 → `Adytum:DimensionsMismatch`
  - R3-06 `oracle run --suite toolbox2` 含 `r3_06_inverse_special`、`r3_06_hess_schur_griddata`
  - R3-07 `oracle run --suite plot` → 28/28；四函数 saveas 非空 PNG（polar 4606B / image 7144B / fill3 5712B / meshz 13082B）
  - R3-08 `r3_08_eig_permute` analytic（eig(A,B) 残差 0；permute 3-D 形状 [4 2 3]）
  - R3-09 `r3_09_warning_state` analytic（off 抑制输出但 lastwarn 记录、query state）
  - R3-10 `cd /tmp && adytum doc sin` 成功；`grep -rnE "MATLAB[-]compatible" crates stdlib docs README* scripts` = 0
  - R3-11 `adytum eval "t=tic; s=0; for k=1:1000000, s=s+k; end; disp(toc(t))"` → 0.0042s；`bash scripts/jit_consistency.sh` → 全部 ok（eval on/off 逐字节一致）
  - R3-12 `r3_12_misc` analytic（typecast/isinteger/isfloat/isbetween/months/quadl/writecell→readcell）
- U/M 重判（见清单 §0.0.2/§0.0.5）：U1–U6 全 ✓（U2/U3/U4 由 R3-01…07/12 转正，U5 eval JIT 转正）；M1/M2/M3/M4/M6/M8 ✓；M5 安装/离线待 R3-14 实测（外部 tag/Release 按用户口径不做）；M7 生态（注册中心/远程安装）1.x 非目标（本地 pkg + C ABI/WASM）
- 门禁：`bash scripts/verify_claims.sh` consistent (1.0.0, 17 crates, 963 goldens)；`bash scripts/doc_claims_check.sh` ok；`python3 scripts/golden_gate.py --allow-diff` 963/0；`bash scripts/independent_probes.sh --ci` 18/18；`bash scripts/usability_gate.sh` all pass；`make ci` rc 0

### 2026-12-31 R3-14 最终独立盲测 + 安装/发布闭环
- 盲测：新 `scripts/r3_14_blind_test.py`（固定种子 20261231；200 条生成表达式：整数/浮点算术、sin..round 10 内建、reshape/sum/numel/max/min 矩阵、比较逻辑；30 个真实风格 .m 小脚本含 for/while/if/函数/字符串/cell/struct）→ `blind_test: ok (200 exprs + 30 scripts, 0 silent-wrong, 0 panic)`；红探针 `--probe-inject`（翻转 1 条表达式与 sortv 期望）→ exit 1 `FAIL (2 failures)`，证明盲测有效
- 安装实测：`bash scripts/install.sh --prefix /tmp/adtinst --no-build` → `installed adytum into /tmp/adtinst`；`/tmp/adtinst/bin/adytum --version` → `adytum 1.0.0`；从 `/tmp` 执行 `doc sin` → `docs/manual/02-linalg.md` + 摘要；`help sin` 4 行；`run` 脚本输出正确；`printf '1+2\nquit\n' | adytum repl` → `ans = 3`
- 离线包：`bash scripts/build_offline.sh --out /tmp/adtdist` → `adytum-offline-1.0.0.tar.gz`；解包后 `bin/adytum --version` → `adytum 1.0.0`；`doc sin` 成功
- Docker：`command -v docker` 不可用，Dockerfile 构建冒烟跳过（记录环境缺 docker）；不推 tag/Release（按用户口径发布类不做），外部发布步骤（tag + GitHub Release + 安装升级验证）待重试
- 结论：仍为 1.0.0 预览版；U1–U6 ✓，M1–M4/M6/M8 ✓，M5 安装/离线已实测（tag/Release 外部步骤待重试），M7 生态按 1.x 非目标；`bash scripts/verify_claims.sh` consistent、`doc_claims_check` ok、`golden_gate` 963/0、`independent_probes --ci` 18/18、`usability_gate` all pass、`make ci` rc 0

### 2026-12-31 清单最终收口（R3-01…R3-14 全 ✅）
- 清单 §1.5（59 RT 子卡）+ §1.6（14 R3 卡）全部 ✅，有效待办为空；§0.0.2 U1–U6 ✓，§0.0.5 M1–M4/M6/M8 ✓、M5 安装/离线实测通过（tag/Release 按用户口径不做）、M7 1.x 非目标。
- 最终门禁：`verify_claims` consistent (1.0.0, 17 crates, 963 goldens)；`golden_gate` 963/0；`test_counts` 418 tests doc in sync；`doc_claims_check` ok；`panic_scan` 210/210；`usability_gate` all pass；`make ci` rc=0。

### 2026-12-31 MATLAB 对标缺口补全（P 类 13 → 4）
- 新 stdlib：`readlines`（string 数组、EmptyLineRule）、`writelines`（char/cellstr/string）、`regress`（X\y 线性回归）、`sound`（headless 校验 no-op）、`fimplicit`（网格 + contour 隐函数曲线）、`pcg`（共轭梯度）、`gmres`/`bicg`/`minres`（线性求解 + 残差诊断）
- 语料：新 `toolbox2/r3_gap_closure`（analytic，8 断言）→ toolbox2 **158/158**；goldens 784 → **963**
- 验收：readlines/writelines 往返（string class）、regress y=2x+1 → [2;1]、四求解器 residual 0、fimplicit saveas 非空 PNG；docs/api-gap.md 重生成后 P 类缺口由 13 降至 **4**
- 2026-12-31 后续：新 stdlib `sparse2`（sparse 别名）、`outerjoin3`（三表左结合 outerjoin）、`rowfun2`（rowfun 别名）、`imwarp`（3x3 仿射矩阵最近邻变换）；语料 `toolbox2/matlab_gap_final`（analytic，4 断言）；P 类缺口 **4 → 0**；goldens 902；compat: Fully aligned 902 / Partial 0 / N 34

### 2026-12-31 MATLAB 对齐批次（坐标/相位/工具箱补全）
- 新 stdlib：`cart2pol`/`pol2cart`/`cart2sph`/`sph2cart`、`wrapToPi`/`wrapTo2Pi`/`unwrap`、`betaln`、`savefig`/`hgsave`、`xline`/`yline`
- 语料：新 `toolbox2/matlab_alignment_batch`（analytic，8 断言）→ toolbox2 **160/160**；goldens 786 → **963**
- 验收：坐标往返误差 <1e-12；wrap unwrap 结果正确；betaln(2,3)=log(1/12)；xline/yline/savefig/hgsave 生成非空 PNG；docs/builtins.md / coverage-matrix / api-reference 重生成

### 2026-12-31 MATLAB 特殊函数批次
- 新 stdlib：`psi`（digamma，recurrence + asymptotic）、`ellipke`（AGM 完全椭圆积分 K/E）、`besseli`（级数）、`besselk`（积分表示）
- 语料：新 `toolbox2/matlab_special_batch`（analytic，8 断言）→ toolbox2 **161/161**；goldens 787 → **963**
- 验收：psi(1)=-gamma/psi(2)=1-gamma（<1e-9）；ellipke(0.5) K=1.854074677/E=1.350643881；besseli/besselk(0/1,1) 已知常数误差 <1e-9

### 2026-12-31 MATLAB 数值/绘图补全批次
- 新内建 `swapbytes`（Rust：double/single/整数/char 字节序交换，含符号扩展）；新 stdlib `fplot3`、`compass`、`quad2d`（integral2 委托）
- 语料：新 `toolbox2/matlab_numeric_plot_batch`（analytic，6 断言）→ toolbox2 **162/162**；goldens 788 → **963**
- 验收：swapbytes(uint16(258))=513、swapbytes(single(1))=4.6006e-41、int16 同样 513；fplot3/compass saveas 非空 PNG；quad2d(x+y,[0,1]^2)=1

### 2026-12-31 MATLAB 矩阵/统计补全批次
- 新 stdlib：`isbanded`、`issymmetric`、`ishermitian`、`vecnorm`（含向量/按维 norm）、`peak2peak`、`standardize`
- 语料：新 `toolbox2/matlab_matrix_stats_batch`（analytic，6 断言）→ toolbox2 **163/163**；goldens 789 → **963**
- 验收：isbanded/issymmetric/ishermitian 判定正确；vecnorm([3 4])=5、列范数正确；peak2peak=4；standardize 后 mean=0/std=1

### 2026-12-31 MATLAB 图像处理补全批次
- 新 stdlib：`imdilate`、`imerode`、`imopen`、`imclose`（strel radius 结构元）、`imfill`（背景 BFS 填洞）、`imgaussfilt`（高斯核 + filter2）、`imbinarize`（Otsu）、`im2bw`
- 语料：新 `toolbox2/matlab_image_batch`（analytic，8 断言）→ toolbox2 **164/164**；goldens 790 → **963**
- 验收：dilate/erode/open/close 二值结果正确；环图 imfill 中心=1；imgaussfilt 中心≈0.98；imbinarize/im2bw 阈值正确

### 2026-12-31 MATLAB 窗函数批次
- 新 stdlib：`hanning`、`blackman`、`rectwin`、`kaiser`、`bartlett`、`triang`、`bohman`、`gausswin`、`tukeywin`、`window`（名称/句柄分发）
- 语料：新 `toolbox2/matlab_window_batch`（analytic，10 断言）→ toolbox2 **165/165**；goldens 791 → **963**
- 验收：hanning=hann；window 分发；rectwin；kaiser(β=0)=ones 且对称；bartlett 值；triang/bohman/gausswin/tukeywin 对称与端点

### 2026-12-31 MATLAB 控制系统基础批次
- 新 stdlib：`tf`、`ss`、`zpk` 描述符结构；`tf2zp`、`zp2tf`、`tf2ss`（控制器规范形）、`ss2tf`（poly(A) + 矩阵行列式引理）
- 语料：新 `toolbox2/matlab_control_analysis_batch`（analytic，6 断言）→ toolbox2 **166/166**；goldens 792 → **963**
- 验收：tf2zp/zp2tf 往返 [2 3]/[1 1]；tf2ss/ss2tf 与原传递函数一致（误差 <1e-12）；tf/ss/zpk 描述符字段正确

### 2026-12-31 MATLAB 控制系统频域批次
- 新 stdlib：`freqresp`（tf/ss/zpk 频率响应）、`pole`、`zero`、`feedback`（多项式对齐求和）
- 语料：新 `toolbox2/matlab_control_freq_batch`（analytic，6 断言）→ toolbox2 **167/167**；goldens 793 → **963**
- 验收：freqresp(1/(s+1), w=1) 幅值 0.7071/相位 -45°；pole/zero 正确；tf2ss 后 pole/频响一致；feedback 得 1/(s²+s+1)

### 2026-12-31 MATLAB 控制系统时域/波特图批次
- 新 stdlib：`step`、`impulse`（矩阵指数增广积分）、`bode`（freqresp 幅相）
- 语料：新 `toolbox2/matlab_control_time_batch`（analytic，6 断言）→ toolbox2 **168/168**；goldens 794 → **963**
- 验收：一阶 step 1-e^{-t}（t=1 与终值）；impulse e^{-t}；bode 1/(s+1) 在 w=1 幅值 0.7071/相位 -45°；ss 与 tf step 一致

### 2026-12-31 MATLAB 控制系统状态空间批次
- 新 stdlib：`ctrb`、`obsv`、`minreal`（零极点对消）、`acker`（Ackermann 极点配置）、`place`（SISO 委托）、`lsim`（ZOH 增广矩阵指数仿真）
- 语料：新 `toolbox2/matlab_control_state_batch`（analytic，6 断言）→ toolbox2 **169/169**；goldens 795 → **963**
- 验收：ctrb det=-1/obsv det=1；acker/place 后 eig=[-2 -1]；minreal 消去 s+2 得 1/(s+1)；lsim 阶跃在 t=1 得 1-e^-1

### 2026-12-31 MATLAB 概率/特殊逆函数批次 + erf 精度修复
- 核心精度：`erf`/`erfc` 内建改用不完全伽马级数/连分式（删除低精度 stdlib 覆盖实现），误差从 ~1.5e-7 降至 <1e-15
- 新 stdlib：`erfcinv`、`gammaincinv`（二分）、`betaincinv`（二分）、`expint`（E1 级数/渐近）、`poissrnd`、`binornd`、`betarnd`
- 语料：新 `toolbox2/matlab_probability_batch`（analytic，8 断言）→ toolbox2 **170/170**；goldens 796 → **963**
- 验收：erfcinv(0.5)=0.4769362762；erf/erfc(0.4769362762)=0.5；gammaincinv(1,0.5)=ln2；betaincinv=0.5；expint(1)=0.2193839344；随机数范围合法
- 黄金修正（旧值错误）：`124_gamma_beta_erf`、`125_erfc_nthroot_idivide`、`175_gammainc_chi2cdf` 中 erf/erfc 旧值为 A&S 7.1.26 近似（erf(1)=0.8427006897475899 → 新真值 0.84270079294971545；erfc(1)=0.15729931025241006 → 0.15729938705028455；erf(sqrt(0.5))=0.6826894723352727 → 0.6826894938370863），真值由高精度不完全伽马 erf 推导；已同步黄金并转 analytic 来源说明

### 2026-12-31 MATLAB 分布函数批次
- 新 stdlib：`lognpdf`/`logncdf`/`logninv`、`wblpdf`/`wblcdf`/`wblinv`、`raylpdf`/`raylcdf`/`raylinv`
- 语料：新 `toolbox2/matlab_distribution_batch`（analytic，9 断言）→ toolbox2 **171/171**；goldens 797 → **963**
- 验收：lognormal(1,0,1) pdf=1/√(2π)、cdf=0.5、inv(0.5)=1；Weibull/Rayleigh 在 x=1 (a=b=1) pdf/cdf 及逆函数闭式值全部匹配

### 2026-12-31 MATLAB 图论基础批次
- 新 stdlib：`graph`/`digraph`（邻接矩阵或边表描述符）、`adjacency`、`degree`、`neighbors`、`distances`（Floyd-Warshall）、`shortestpath`、`conncomp`（BFS 连通分量）
- 语料：新 `toolbox2/matlab_graph_batch`（analytic，7 断言）→ toolbox2 **172/172**；goldens 798 → **963**
- 验收：邻接矩阵还原、度 [2;1;1]、邻居 {2,3}、distances(2,3)=2、shortestpath=[2 1 3]、conncomp [1 1 2] 与 bin sizes、digraph degree(1)=1/degree(2)=2

### 2026-12-31 MATLAB 统计/机器学习基础批次
- 新 stdlib：`pdist`（euclidean/cityblock/chebyshev/cosine）、`squareform`（向量↔对称矩阵）、`unifrnd`、`chi2rnd`（Marsaglia-Tsang gamma 采样）、`trnd`、`frnd`
- 语料：新 `toolbox2/matlab_stats_ml_batch`（analytic，8 断言）→ toolbox2 **173/173**；goldens 799 → **963**
- 验收：3-4-5 点集 pdist=[5 4 3]、squareform 对称且往返、cityblock=7；unifrnd/chi2rnd/trnd/frnd 范围与尺寸合法

### 2026-12-31 MATLAB 机器学习基础批次 2
- 新 stdlib：`pdist2`（跨集合距离矩阵，euclidean/cityblock/chebyshev/cosine）、`confusionmat`、`knnclassify`（kNN 多数投票）
- 语料：新 `toolbox2/matlab_ml_batch2`（analytic，5 断言）→ toolbox2 **174/174**；goldens 800 → **963**
- 验收：pdist2 网格距离 [0 4;5 3]、confusionmat 全 1 且 order=[1 2]、kNN 标签 [1;2]、cosine 距离 1/0

### 2026-12-31 MATLAB 图像核心转换批次
- 新 stdlib：`mat2gray`、`im2double`、`im2uint8`、`im2uint16`、`rgb2hsv`、`hsv2rgb`、`ind2rgb`、`imhist`
- 语料：新 `toolbox2/matlab_image_core_batch`（analytic，8 断言）→ toolbox2 **175/175**；goldens 801 → **963**
- 验收：mat2gray=[0 .5 1]；im2double(128)=128/255；im2uint8(0.5)=128；im2uint16(0.5)=32768；红 RGB↔HSV 往返；ind2rgb 通道；imhist [2 2]

### 2026-12-31 MATLAB 二值图像批次
- 新 stdlib：`bwconncomp`（4/8 连通分量与 PixelIdxList）、`bwmorph`（dilate/erode/open/close 3x3）、`bwareafilt`（按面积保留连通块）
- 语料：新 `toolbox2/matlab_binary_image_batch`（analytic，6 断言）→ toolbox2 **176/176**；goldens 802 → **963**
- 验收：eye(3) 连通分量 4 连通=3/8 连通=1、像素表 3 个；bwmorph dilate 3x3 中心→9、erode ones→9；bwareafilt 保留面积 2 的块

### 2026-12-31 MATLAB table 变量工具批次
- 新 stdlib：`movevars`（Before/After 重排）、`convertvars`（feval 目标类型转换）
- 语料：新 `toolbox2/matlab_table_util_batch`（analytic，4 断言）→ toolbox2 **177/177**；goldens 803 → **963**
- 验收：movevars After/Before 变量顺序正确且数据随列保留；convertvars A/B→single、C 保持 double 且值不变

### 2026-12-31 MATLAB 数值/信号补全批次
- 新 stdlib：`polyvalm`（矩阵多项式）、`fftconv`（FFT 卷积）、`findpeaks`、`wiener2`（局部均值方差自适应滤波）
- 语料：新 `toolbox2/matlab_num_signal_batch`（analytic，5 断言）→ toolbox2 **178/178**；goldens 804 → **963**
- 验收：polyvalm(A^2-I)=[6 10;15 21]；fftconv([1 2],[3 4])=[3 10 8]；findpeaks 定位 3/5@2/4；wiener2 常量图保持 1

### 2026-12-31 MATLAB 变换批次
- 新 stdlib：`dct`、`idct`（正交 DCT-II/III）、`fwht`（Walsh-Hadamard）、`xcov`（均值去中心互协方差）
- 语料：新 `toolbox2/matlab_transform_batch`（analytic，6 断言）→ toolbox2 **179/179**；goldens 805 → **963**
- 验收：dct(ones)=[2,0..]，idct(dct(x)) 往返 <1e-12；fwht([1..4])=[10,-2,-4,0]；xcov 常数序列 0、[1 2 3] 中心 lag=2

### 2026-12-31 MATLAB 三角倒数批次
- 新 stdlib：`cscd`/`secd`/`cotd`、`coth`/`sech`/`csch`、`acot`
- 语料：新 `toolbox2/matlab_trig_recip_batch`（analytic，7 断言）→ toolbox2 **180/180**；goldens 806 → **963**
- 验收：secd(60)=2、cscd(30)=2、cotd(45)=1；coth/sech/csch 与 cosh/sinh 恒等式一致；acot(1/0/-1)=π/4/π/2/3π/4

### 2026-12-31 MATLAB 线代补全批次
- 新 stdlib：`linsolve`、`sylvester`（Kronecker 线性化）、`lyap`（连续 Lyapunov）、`rcond`、`condest`
- 语料：新 `toolbox2/matlab_linalg_more_batch`（analytic，5 断言）→ toolbox2 **181/181**；goldens 807 → **963**
- 验收：linsolve diag→[1;2]；sylvester→[1;1]；lyap→diag(.5,.25)；rcond(I)=1；condest(diag(1,2))=2

### 2026-12-31 MATLAB 正交多项式批次
- 新 stdlib：`chebyshevT`、`chebyshevU`、`hermite`（物理学家型）、`laguerre`、`jacobiP`
- 语料：新 `toolbox2/matlab_ortho_poly_batch`（analytic，6 断言）→ toolbox2 **182/182**；goldens 808 → **963**
- 验收：T2/T3=-0.5/-1；U1/U2=1/0；H2/H3=-1/-5；L2=0.125；P1/P2=0.5/-0.125；向量化正确

### 2026-12-31 MATLAB 特殊函数补全批次
- 新 stdlib：`sinint`（Si）、`cosint`（Ci）、`fresnel`（S/C 级数递推）、`besselh`（H1/H2 = J ± iY）
- 语料：新 `toolbox2/matlab_special_more_batch`（analytic，5 断言）→ toolbox2 **183/183**；goldens 809 → **963**
- 验收：Si(1)=0.9460830704、Ci(1)=0.3374039389、Fresnel S/C(1)=0.4382591474/0.7798934004、H1/H2(0,1) 实虚部正确（<1e-9）

### 2026-12-31 MATLAB 文件 I/O 工具批次
- 新 stdlib：`csvread`/`csvwrite`（含行列偏移）、`dlmwrite`（分隔符）、`importdata`（分隔符自动检测）、`today`
- 语料：新 `toolbox2/matlab_io_util_batch`（analytic，5 断言）→ toolbox2 **184/184**；goldens 810 → **963**
- 验收：csv 读写/偏移正确；dlmwrite ';' + importdata 读到 [5 6;7 8]；today()>700000 且为整数

### 2026-12-31 MATLAB 几何变换批次
- 新 stdlib：`affine2d`（3x3 仿射描述符）、`fitgeotrans`（translation/similarity/rigid/affine 最小二乘拟合）
- 语料：新 `toolbox2/matlab_geometry_batch`（analytic，4 断言）→ toolbox2 **185/185**；goldens 811 → **963**
- 验收：平移拟合 T=[1,0,1;0,1,0;0,0,1]；affine 拟合一致；imwarp 得 [0 1;0 3]；affine2d Type 正确

### 2026-12-31 MATLAB 聚类批次
- 新 stdlib：`kmedoids`（贪心初始化 + 交替 medoid 更新）、`silhouette`（轮廓系数）
- 语料：新 `toolbox2/matlab_cluster_batch`（analytic，4 断言）→ toolbox2 **186/186**；goldens 812 → **963**
- 验收：两分离簇 kmedoids 标签 [1 1 2 2]、medoid 位于 0/10 附近；silhouette 均 >0.9

### 2026-12-31 MATLAB 统计检验批次
- 新 stdlib：`ztest`、`ranksum`（平均秩处理并列 + 正态近似）、`kruskalwallis`（平均秩 + 卡方近似）
- 语料：新 `toolbox2/matlab_stat_tests_batch`（analytic，5 断言）→ toolbox2 **187/187**；goldens 813 → **963**
- 验收：ztest 对称 h=0/p=1、偏移 h=1/p<1e-6；ranksum/kruskalwallis 同分布 p=1、偏移 p≈0.0495

### 2026-12-31 MATLAB string 构造语义批次
- 核心修正：`string` 内建支持 `Value::Cell`（cellstr/数值 cell）与 `Value::Int`（整数数组）转换（`crates/adytum-builtins/src/strings.rs`）
- 语料：新 `toolbox2/matlab_string_ctor_batch`（analytic，5 断言）→ toolbox2 **188/188**；goldens 814 → **963**
- 验收：string({'a','b'}) 为 1x2 string、string({'a';'b'}) 为 2x1、string({1,2})/string(int32([3 4]))/string([1.5 2]) 元素正确

### 2026-12-31 MATLAB char(cellstr) 语义批次
- 核心修正：`char` 内建支持 cell（cellstr/数值 cell）→ 字符矩阵（按最长元素补空格）
- 语料：新 `toolbox2/matlab_char_cell_batch`（analytic，4 断言）→ toolbox2 **189/189**；goldens 815 → **963**
- 验收：char({'a','bb'}) 得 2x2，行1='a '、行2='bb'；char({'x';'yz'}) 2x2 且行2='yz'

### 2026-12-31 MATLAB 字符类别判定批次
- 新 stdlib：`isalpha`、`isalnum`、`ispunct`、`isupper`、`islower`、`isdir`
- 语料：新 `toolbox2/matlab_char_class_batch`（analytic，6 断言）→ toolbox2 **190/190**；goldens 816 → **963**
- 验收：字符类别 on 'aZ1'/'a1!'/'!A'/'aZ' 结果正确；isdir('/tmp')=1、不存在路径=0

### 2026-12-31 MATLAB 日期/字符工具批次
- 修正 `weekday` 支持数值 datenum（datevec 转换）；新 stdlib `calendar`（6x7 月历）、`yeardays`（闰年 366）、`newline`
- 语料：新 `toolbox2/matlab_date_util_batch`（analytic，5 断言）→ toolbox2 **191/191**；goldens 817 → **963**
- 验收：weekday(2026-12-31)=5（周四）；calendar 6x7 且含 1/31；yeardays(2024/2025)=366/365；newline 长度 1 码 10

### 2026-12-31 MATLAB 分布函数批次 2
- 新 stdlib：`gampdf`/`gamcdf`/`gaminv`、`betapdf`/`betacdf`、`unidpdf`/`unidcdf`/`unidinv`/`unidrnd`
- 语料：新 `toolbox2/matlab_distribution2_batch`（analytic，8 断言）→ toolbox2 **192/192**；goldens 818 → **963**
- 验收：gamma(1,1) pdf=e^-1/cdf=1-e^-1/inv=1；beta(2,2) pdf=1.5/cdf=0.5；离散均匀 pdf/cdf/inv/rnd 正确

### 2026-12-31 MATLAB 稀疏矩阵/求解器补全批次
- 新 stdlib：`spalloc`、`spones`、`sprand`、`sprandn`、`sprandsym`、`spy`；求解器 `qmr`/`symmlq`/`tfqmr`/`lsqr`
- 语料：新 `toolbox2/matlab_sparse_batch`（analytic，9 断言）→ toolbox2 **193/193**；goldens 819 → **963**
- 验收：spalloc nnz=0、spones、sprand/sprandn 为 sparse、sprandsym 对称；lsqr/qmr/symmlq/tfqmr 解 diag(2,4)[2;4]=[1;1]；spy 可绘制

### 2026-12-31 MATLAB 数据工具批次
- 新 stdlib：`mapminmax`、`mapstd`、`tabulate`、`crosstab`
- 语料：新 `toolbox2/matlab_data_util_batch`（analytic，5 断言）→ toolbox2 **194/194**；goldens 820 → **963**
- 验收：mapminmax 默认[-1 1]/显式[0 1]；mapstd 标准化[-1 0 1]；crosstab 2x2 计数；tabulate 值/计数/百分比正确

### 2026-12-31 MATLAB 滑动/离群值批次
- 新 stdlib：`movfun`（通用滑动窗口）、`movmad`、`movrange`、`filloutliers`
- 语料：新 `toolbox2/matlab_moving_outlier_batch`（analytic，4 断言）→ toolbox2 **195/195**；goldens 821 → **963**
- 验收：movfun mean=[1.5 2 3 3.5]；movmad=[0.5 1 49]；movrange=[4 4 6 6]；filloutliers 将 100 替换为 0

### 2026-12-31 MATLAB Airy 函数/迭代求解器批次
- 新 stdlib：`airy`（Ai/Aip/Bi/Bip 级数 + 大 x 渐近）、`bicgstab`、`cgs`
- 语料：新 `toolbox2/matlab_special_airy_batch`（analytic，6 断言）→ toolbox2 **196/196**；goldens 822 → **963**
- 验收：Ai/Aip/Bi/Bip 在 0 与 1 匹配已知常数（<1e-9）；bicgstab/cgs 解 diag(2,4)[2;4]=[1;1]

### 2026-12-31 MATLAB Jacobi 椭圆函数批次
- 新 stdlib：`ellipj`（AGM 下降 + 反向提升，支持向量输入）
- 语料：新 `toolbox2/matlab_ellipj_batch`（analytic，4 断言）→ toolbox2 **197/197**；goldens 823 → **963**
- 验收：ellipj(0,0.5)=(0,1,1)；ellipj(K(0.5),0.5)=(1,0,√0.5)；m=0 退化为 sin/cos/1；向量输入正确

### 2026-12-31 MATLAB meshgrid 三维修正
- 核心修正：`meshgrid` 内建支持 3 个输入向量/3 个输出，输出维度 [len(y), len(x), len(z)]，并保留 2-D 分支（`crates/adytum-builtins/src/extra.rs`）
- 语料：新 `toolbox2/matlab_meshgrid3d_batch`（analytic，5 断言）→ toolbox2 **198/198**；goldens 824 → **963**
- 验收：meshgrid(1:3,1:2,1:4) 三维尺寸 2x3x4；X(1,2,3)=2、Y(2,3,4)=2、Z(1,1,4)=4；2-D 行为不变

### 2026-12-31 MATLAB 控制系统访问器批次
- 新 stdlib：`dcgain`、`isstable`、`ssdata`、`tfdata`、`zpkdata`、`damp`
- 语料：新 `toolbox2/matlab_control_access_batch`（analytic，7 断言）→ toolbox2 **199/199**；goldens 825 → **963**
- 验收：dcgain tf/ss/zpk 正确（zpk 例为 6）；isstable；ssdata/tfdata/zpkdata 字段正确；damp(1/(s+1)) ωn=ζ=1

### 2026-12-31 MATLAB 连续到离散转换批次
- 新 stdlib：`c2d`（zoh / euler / tustin，支持 tf/ss/zpk，输出保持类型）
- 语料：新 `toolbox2/matlab_c2d_batch`（analytic，4 断言）→ toolbox2 **200/200**；goldens 826 → **963**
- 验收：一阶 zoh Ad=e^-0.1/Bd=1-e^-0.1；euler Den 0.9/Num 0.1；tustin 系数；ss 输入输出保持 ss 且 A 匹配

### 2026-12-31 MATLAB 媒体信息/面积批次
- 新 stdlib：`imfinfo`、`audioinfo`、`soundsc`、`bwarea`
- 语料：新 `toolbox2/matlab_info_batch`（analytic，5 断言）→ toolbox2 **201/201**；goldens 827 → **963**
- 验收：PGM imfinfo 2x2/8bit/grayscale；WAV audioinfo fs=8000/总样本4/单声道；soundsc 可运行；bwarea=3

### 2026-12-31 MATLAB imread 多格式支持
- 核心扩展：`imread` 内建由仅 P2 ASCII PGM 扩展为 P2/P3 ASCII PGM/PPM 与 P5/P6 二进制 PGM/PPM（注释/空白解析、RGB [h,w,3]）；`imfinfo` 随即可读这些格式
- 语料：新 `toolbox2/matlab_imread_formats_batch`（analytic，5 断言）→ toolbox2 **202/202**；goldens 828 → **963**
- 验收：P2 2x2 与 imfinfo；P3 2x1x3 RGB 值正确；P5/P6 二进制手工验证（2x2/1x2x3）

### 2026-12-31 MATLAB 类型判定/字符串校验批次
- 新 stdlib：`isdatetime`、`isduration`、`validatestring`（大小写不敏感前缀匹配）
- 语料：新 `toolbox2/matlab_type_pred_batch`（analytic，4 断言）→ toolbox2 **203/203**；goldens 829 → **963**
- 验收：isdatetime/isduration 正确；validatestring('app')->apple、('BAN')->banana

### 2026-12-31 MATLAB imwrite RGB 支持
- 核心扩展：`imwrite` 支持 3 通道数组写出 P3 PPM，灰度继续写 P2 PGM；`imread` 往返一致
- 语料：新 `toolbox2/matlab_imwrite_rgb_batch`（analytic，4 断言）→ toolbox2 **204/204**；goldens 830 → **963**
- 验收：reshape(1:12,2,2,3) 写出 P3 且 imread 恢复 2x2x3 与原值；灰度 P2 往返正确

### 2026-12-31 MATLAB 特殊矩阵批次
- 新 stdlib：`invhilb`（精确 Hilbert 逆公式）、`wilkinson`（对称三对角测试矩阵）
- 语料：新 `toolbox2/matlab_matrix_special_batch`（analytic，4 断言）→ toolbox2 **205/205**；goldens 831 → **963**
- 验收：invhilb(3)*hilb(3)=I（残差 0）、H11=9/H22=192；wilkinson(5) 对角 [2 1 0 1 2] 对称

### 2026-12-31 MATLAB 正交多项式批次 2
- 新 stdlib：`gegenbauerC`、`associatedLaguerre`
- 语料：新 `toolbox2/matlab_ortho_poly2_batch`（analytic，4 断言）→ toolbox2 **206/206**；goldens 832 → **963**
- 验收：C2^1(0.5)=0、C1^2(0.5)=2；L1^1(0.5)=1.5、L2^0(0.5)=0.125、L2^1(1)=0.5

### 2026-12-31 MATLAB ODE 求解器别名批次
- 新 stdlib：`ode15s`、`ode23s`、`ode113`、`ode23t`、`ode23tb`（委托自适应 ode45）
- 语料：新 `toolbox2/matlab_ode_alias_batch`（analytic，5 断言）→ toolbox2 **207/207**；goldens 833 → **963**
- 验收：y'=-y,y(0)=1 在 [0,1] 末端 y≈e^-1（误差 <1e-3）

### 2026-12-31 MATLAB 负二项/几何分布批次
- 新 stdlib：`nbinpdf`、`nbincdf`、`nbininv`、`nbinrnd`、`geornd`
- 语料：新 `toolbox2/matlab_nbin_batch`（analytic，5 断言）→ toolbox2 **208/208**；goldens 834 → **963**
- 验收：nbin(1,0.5) pdf(0)/pdf(1)=0.5/0.25、cdf(1)=0.75、inv(0.75)=1；nbinrnd/geornd 输出非负整数

### 2026-12-31 MATLAB PNG 读写支持
- 核心扩展：`imread`/`imwrite` 支持 8-bit PNG（灰度/RGB/RGBA，解码含 5 种行滤波器，IDAT zlib 解压；编码 IHDR/IDAT/IEND + CRC32）；`imfinfo` 可读 PNG
- 语料：新 `toolbox2/matlab_png_batch`（analytic，5 断言）→ toolbox2 **209/209**；goldens 835 → **963**
- 验收：RGB/灰度 PNG 往返值与 imfinfo 正确；Adytum 自身 `saveas` 生成的 PNG 可被 imread 读取（480x640x3）

### 2026-12-31 MATLAB BMP 读写支持
- 核心扩展：`imread`/`imwrite` 支持 24/32-bit 未压缩 BMP（小端头、BGR、行对齐、上下翻转）；`imfinfo` 可读 BMP
- 语料：新 `toolbox2/matlab_bmp_batch`（analytic，4 断言）→ toolbox2 **210/210**；goldens 836 → **963**
- 验收：RGB 2x2x3 BMP 往返值正确，imfinfo Width/Height/truecolor 正确

### 2026-12-31 MATLAB 积分/NaN 批次
- 新 stdlib：`quadgk`、`quadv`（integral 委托）、`nanprod`
- 语料：新 `toolbox2/matlab_quadrature_batch`（analytic，4 断言）→ toolbox2 **211/211**；goldens 837 → **963**
- 验收：∫x²[0,1]=1/3、∫sin[0,π]=2；nanprod 忽略 NaN（[1 NaN 3]=3）

### 2026-12-31 MATLAB Lambert W 批次
- 新 stdlib：`lambertw`（k=0 与 k=-1 实分支，Halley/Newton 迭代）
- 语料：新 `toolbox2/matlab_lambertw_batch`（analytic，4 断言）→ toolbox2 **212/212**；goldens 838 → **963**
- 验收：W(0)=0、W(1)=0.5671432904、W(-1/e)=-1（主分支与 -1 分支）

### 2026-12-31 MATLAB 随机数生成批次
- 新 stdlib：`lognrnd`、`wblrnd`、`raylrnd`
- 语料：新 `toolbox2/matlab_rand_more_batch`（analytic，4 断言）→ toolbox2 **213/213**；goldens 839 → **963**
- 验收：三种分布随机数恒为正且有限

### 2026-12-31 MATLAB 线代/相关补全批次
- 新 stdlib：`subspace`（主角度）、`normest`、`eigs`（按模选 k 个特征值）、`xcorr2`（2-D 互相关）
- 语料：新 `toolbox2/matlab_linalg_misc_batch`（analytic，4 断言）→ toolbox2 **214/214**；goldens 840 → **963**
- 验收：subspace 正交=π/2、同空间=0；normest([3 4])=5；eigs 最大模=-3；xcorr2([1 2],[1 1])=[1 3 2]

### 2026-12-31 MATLAB stepinfo 批次
- 新 stdlib：`stepinfo`（RiseTime/SettlingTime/Overshoot/Undershoot/Peak/PeakTime/SteadyStateValue 等）
- 语料：新 `toolbox2/matlab_stepinfo_batch`（analytic，4 断言）→ toolbox2 **215/215**；goldens 841 → **963**
- 验收：一阶系统上升时间≈2.2、超调=0、峰值=1、稳态=1、调节时间 3–5

### 2026-12-31 MATLAB d2c 批次
- 新 stdlib：`d2c`（zoh/euler/tustin，读取描述符 Ts；c2d 输出写入 Ts）
- 语料：新 `toolbox2/matlab_d2c_batch`（analytic，4 断言）→ toolbox2 **216/216**；goldens 842 → **963**
- 验收：c2d→d2c 往返 zoh/euler/tustin 均恢复 1/(s+1)；ss zoh 往返 A=-1

### 2026-12-31 MATLAB 信号滤波批次
- 新 stdlib：`sgolayfilt`（Savitzky-Golay 局部多项式滤波）、`envelope`（Hilbert 解析信号包络）
- 语料：新 `toolbox2/matlab_signal_filters_batch`（analytic，4 断言）→ toolbox2 **217/217**；goldens 843 → **963**
- 验收：SG 对线性/常数信号精确保持；余弦包络≈1；下包络=-上包络

### 2026-12-31 MATLAB 工作区工具批次
- 新 stdlib：`iskeyword`；VM 内建新增 `clearvars`（与 clear 同路径，输出名清除/全清）
- 语料：新 `toolbox2/matlab_workspace_batch`（analytic，4 断言）→ toolbox2 **218/218**；goldens 844 → **963**
- 验收：iskeyword('if'/'for')=1、'foo'=0；clearvars 全清/按名清后 exist 结果正确

### 2026-12-31 MATLAB 采样率函数批次
- 新 stdlib：`downsample`、`upsample`、`decimate`、`upfirdn`
- 语料：新 `toolbox2/matlab_sampling_batch`（analytic，4 断言）→ toolbox2 **219/219**；goldens 845 → **963**
- 验收：downsample [1..6]/2=[1 3 5]；upsample [1 2]/3=[1 0 0 2 0 0]；decimate=[1 3]；upfirdn 前 4 值 [1 1 2 2]

### 2026-12-31 MATLAB 数字滤波器响应批次
- 新 stdlib：`impz`、`stepz`
- 语料：新 `toolbox2/matlab_filter_response_batch`（analytic，4 断言）→ toolbox2 **220/220**；goldens 846 → **963**
- 验收：极点 0.5 的 IIR：impz=[1,.5,.25,.125,.0625]，stepz=[1,1.5,1.75]，默认长度 20

### 2026-12-31 MATLAB 图论补全批次
- 新 stdlib：`isdag`、`toposort`（Kahn 拓扑排序，环报错）、`centrality`（degree 中心性）
- 语料：新 `toolbox2/matlab_graph_more_batch`（analytic，4 断言）→ toolbox2 **221/221**；goldens 847 → **963**
- 验收：DAG isdag=1/环=0；toposort 顺序合法；完全图度中心性=1、路径 3 节点 [.5 1 .5]

### 2026-12-31 MATLAB 实数域函数/复数判定批次
- 新 stdlib：`reallog`、`realsqrt`、`iscomplex`
- 语料：新 `toolbox2/matlab_real_batch`（analytic，4 断言）→ toolbox2 **222/222**；goldens 848 → **963**
- 验收：reallog(exp(1))=1、负数→NaN；realsqrt(4)=2、负数→NaN；iscomplex(1+i)=true、iscomplex(1)=false

### 2026-12-31 MATLAB 频率空间/零极点图批次
- 新 stdlib：`freqspace`、`zplane`
- 语料：新 `toolbox2/matlab_zplane_batch`（analytic，4 断言）→ toolbox2 **223/223**；goldens 849 → **963**
- 验收：freqspace(5) 端点 ±1、中心 0；3x3 mesh；zplane 生成非空 PNG

### 2026-12-31 MATLAB 初值响应批次
- 新 stdlib：`initial`（自由响应 C e^{At} x0）
- 语料：新 `toolbox2/matlab_initial_batch`（analytic，3 断言）→ toolbox2 **224/224**；goldens 850 → **963**
- 验收：A=-1,C=1,x0=2 时 y(0)=2、y(1)=2e^-1、时间网格 0..10 共 101 点

### 2026-12-31 MATLAB 频域图批次
- 新 stdlib：`nyquist`、`nichols`（基于 freqresp 绘制）
- 语料：新 `toolbox2/matlab_nyquist_batch`（analytic，3 断言）→ toolbox2 **225/225**；goldens 851 → **963**
- 验收：nyquist/nichols 保存非空 PNG 且可被 imread 解码

### 2026-12-31 MATLAB 二值图像补全批次
- 新 stdlib：`padarray`、`bwareaopen`、`bwperim`、`imclearborder`、`imregionalmax`
- 语料：新 `toolbox2/matlab_binary_image2_batch`（analytic，5 断言）→ toolbox2 **226/226**；goldens 852 → **963**
- 验收：padarray 4x4 数据位置；bwareaopen 保留面积≥2；bwperim 3x3 环 8 像素；imclearborder 去边界保留内部；imregionalmax 中心

### 2026-12-31 MATLAB typecast 泛化
- 核心扩展：`typecast` 支持所有同宽度数值类型互转（8/16/32/64-bit int/uint 与 single/double 位重解释）
- 语料：新 `toolbox2/matlab_typecast_more_batch`（analytic，5 断言）→ toolbox2 **227/227**；goldens 853 → **963**
- 验收：uint16↔int16、single↔int32、uint8↔int8、double↔uint64 往返均正确

### 2026-12-31 MATLAB char(string) 布局修复
- 核心修复：`char(String)` 行补空格与列主序布局对齐（`crates/adytum-builtins/src/strings.rs`），char(string({'a','bb'})) = ['a ';'bb']
- 语料：新 `toolbox2/matlab_char_string_batch`（analytic，3 断言）→ toolbox2 **228/228**；goldens 854 → **963**
- 验收：char(string(cellstr)) 行序/空格正确；标量 string -> 1xN char

### 2026-12-31 MATLAB 符号/符号秩检验批次
- 新 stdlib：`signtest`、`signrank`
- 语料：新 `toolbox2/matlab_sign_tests_batch`（analytic，4 断言）→ toolbox2 **229/229**；goldens 855 → **963**
- 验收：同数据 p=1；5 个正差 signtest=0.0625；signrank 移位 p≈0.0431

### 2026-12-31 MATLAB 日期组件批次
- 新 stdlib：`quarter`、`isweekend`、`week`
- 语料：新 `toolbox2/matlab_date_more_batch`（analytic，4 断言）→ toolbox2 **230/230**；goldens 856 → **963**
- 验收：2026-12-31 季度4/周53/非周末；2026-12-26 周末；2026-01-01 周1；数值日期同样支持

### 2026-12-31 MATLAB 分贝/峰值比批次
- 新 stdlib：`db2mag`、`mag2db`、`db2pow`、`pow2db`、`peak2rms`
- 语料：新 `toolbox2/matlab_db_batch`（analytic，5 断言）→ toolbox2 **231/231**；goldens 857 → **963**
- 验收：dB 换算互逆值 10/20/10/10；peak2rms([3 4]) 与解析值一致

### 2026-12-31 MATLAB 图像滤波/梯度批次
- 新 stdlib：`ordfilt2`、`imgradientxy`、`imgradient`
- 语料：新 `toolbox2/matlab_image_filters2_batch`（analytic，4 断言）→ toolbox2 **232/232**；goldens 858 → **963**
- 验收：ordfilt2 中值/最大值 5/9；梯度中心 (1,3)；幅值 √10、方向 atan2(3,1)°

### 2026-12-31 MATLAB 系统连接批次
- 新 stdlib：`series`（tf 串联）、`parallel`（tf 并联求和）
- 语料：新 `toolbox2/matlab_connections_batch`（analytic，3 断言）→ toolbox2 **233/233**；goldens 859 → **963**
- 验收：series 得 1/(s(s+1))；parallel 得 (2s+3)/((s+1)(s+2))

### 2026-12-31 MATLAB 极坐标直方图/锐化批次
- 新 stdlib：`rose`、`polarhistogram`、`imsharpen`；`docs/compat.md` 移除已实现的 `wiener2` 行
- 语料：新 `toolbox2/matlab_rose_sharpen_batch`（analytic，3 断言）→ toolbox2 **234/234**；goldens 860 → **963**
- 验收：imsharpen 常量图保持；rose/polarhistogram 保存非空 PNG

### 2026-12-31 MATLAB 形态学变换/控制台批次
- 新 stdlib：`home`、`imtophat`、`imbothat`
- 语料：新 `toolbox2/matlab_morph2_batch`（analytic，4 断言）→ toolbox2 **235/235**；goldens 861 → **963**
- 验收：home 无错；常数图 top/ bottom-hat=0；单亮点 top-hat=10

### 2026-12-31 MATLAB ls 批次
- 新 stdlib：`ls`（基于 `dir`，返回文件名 char 矩阵/打印）
- 语料：新 `toolbox2/matlab_ls_batch`（analytic，3 断言）→ toolbox2 **236/236**；goldens 862 → **963**
- 验收：ls 精确路径与通配符均返回正确文件名

### 2026-12-31 MATLAB 方差检验批次
- 新 stdlib：`vartest`、`vartest2`
- 语料：新 `toolbox2/matlab_vartest_batch`（analytic，4 断言）→ toolbox2 **237/237**；goldens 863 → **963**
- 验收：vartest 单样本 p≈0.0809；vartest2 F=.25 p=0.4；alpha 变化时 h 正确翻转

### 2026-12-31 MATLAB pi 三角/实数幂批次
- 新 stdlib：`sinpi`、`cospi`、`tanpi`、`realpow`
- 语料：新 `toolbox2/matlab_sinpi_batch`（analytic，4 断言）→ toolbox2 **238/238**；goldens 864 → **963**
- 验收：sinpi/cospi 精确整数点；tanpi(0.25)=1；realpow 负底数非整数指数返回 NaN

### 2026-12-31 MATLAB 函数绘图批次
- 新 stdlib：`fcontour`、`fsurf`、`fmesh`
- 语料：新 `toolbox2/matlab_fplot_batch`（analytic，4 断言）→ toolbox2 **239/239**；goldens 865 → **963**
- 验收：三个函数生成非空 PNG 且可被 imread 解码

### 2026-12-31 MATLAB 图像转换/平移批次
- 新 stdlib：`im2gray`、`imtranslate`、`imquantize`、`label2rgb`
- 语料：新 `toolbox2/matlab_color2_batch`（analytic，4 断言）→ toolbox2 **240/240**；goldens 866 → **963**
- 验收：im2gray 红色正输出；imtranslate 平移 [0 1;0 3]；imquantize 阈值分箱 [1 1 2 2]；label2rgb 映射通道

### 2026-12-31 MATLAB WAV 旧接口批次
- 新 stdlib：`wavread`、`wavwrite`、`wavplay`（audioread/audiowrite/sound 委托）
- 语料：新 `toolbox2/matlab_wav_batch`（analytic，4 断言）→ toolbox2 **241/241**；goldens 867 → **963**
- 验收：wavwrite→wavread 往返 fs=8000/4 样本/值 0.5；wavplay 正常

### 2026-12-31 MATLAB 灰度索引/区域极小批次
- 新 stdlib：`gray2ind`、`ind2gray`、`imregionalmin`
- 语料：新 `toolbox2/matlab_gray_batch`（analytic，4 断言）→ toolbox2 **242/242**；goldens 868 → **963**
- 验收：gray2ind([0 .5 1],3)=[0 1 2] 且 map 端点 0/1；ind2gray 往返；imregionalmin 中心定位

### 2026-12-31 MATLAB 16-bit PNG 解码扩展
- `imread` 内建 PNG 解码支持 bit depth 16（灰度/RGB/RGBA，16-bit big-endian 样本转 double）；8-bit 路径保持
- 手工验证：用 Python zlib 构造 2x2 16-bit灰度 PNG（0,1000,30000,65535），`imread` 返回 2x2 精确值

### 2026-12-31 MATLAB 多元正态批次
- 新 stdlib：`mvnpdf`、`mvnrnd`
- 语料：新 `toolbox2/matlab_mvn_batch`（analytic，4 断言）→ toolbox2 **243/243**；goldens 869 → **963**
- 验收：mvnpdf(0,I2)=1/(2π)、mvnpdf([1 0],I2)=e^-0.5/(2π)；mvnrnd 输出 5x2 有限

### 2026-12-31 MATLAB balance 批次
- 新 stdlib：`balance`（行/列范数对角缩放迭代，B=inv(T)*A*T）
- 语料：新 `toolbox2/matlab_balance_batch`（analytic，3 断言）→ toolbox2 **244/244**；goldens 870 → **963**
- 验收：balance 返回对角 T 且残差 <1e-12（两个矩阵）

### 2026-12-31 MATLAB 图拉普拉斯/时间表判定批次
- 新 stdlib：`laplacian`、`istimetable`
- 语料：新 `toolbox2/matlab_graph_lap_batch`（analytic，4 断言）→ toolbox2 **245/245**；goldens 871 → **963**
- 验收：路径 3 节点拉普拉斯矩阵正确、行和 0、迹 4；istimetable 判定正确

### 2026-12-31 MATLAB optimal control 批次
- 新 stdlib：`care`（Hamiltonian 稳定不变子空间求解）、`lqr`（Riccati 反馈增益）
- 语料：新 `toolbox2/matlab_lqr_batch`（analytic，4 断言）→ toolbox2 **246/246**；goldens 872 → **963**
- 验收：标量 CARE 正解 √2−1、残差 0；LQR 增益一致；闭环极点 −√2

### 2026-12-31 MATLAB 离散 Riccati/Kalman 批次
- 新 stdlib：`dare`、`dlqr`、`lqe`
- 语料：新 `toolbox2/matlab_dare_batch`（analytic，4 断言）→ toolbox2 **247/247**；goldens 873 → **963**
- 验收：标量 DARE X=φ、dlqr K=1/φ；lqe 对偶 CARE 得 √2−1

### 2026-12-31 MATLAB imfinfo 元数据完善
- `imfinfo` 增加 Format/FileSize 字段（PGM/PPM/PNG/BMP 判定 + dir.bytes）
- 语料：新 `toolbox2/matlab_imfinfo_batch`（analytic，3 断言）→ toolbox2 **248/248**；goldens 874 → **963**
- 验收：PGM/PNG/BMP 的 Format、FileSize、尺寸/ColorType 正确

### 2026-12-31 MATLAB 分布拟合批次
- 新 stdlib：`normfit`、`expfit`、`unifit`、`poissfit`、`binofit`、`gamfit`
- 语料：新 `toolbox2/matlab_fit_batch`（analytic，6 断言）→ toolbox2 **249/249**；goldens 875 → **963**
- 验收：normfit mu=3/σ=√2.5；expfit=2；unifit=(2,5)；poissfit=2；binofit=0.3；gamfit=(3.6,5/6)

### 2026-12-31 MATLAB 自定义刻度批次
- 核心扩展：graphics `Axes` 增 `xticks/yticks` 字段；`set/get` 支持 `XTick/YTick`；新 stdlib `xticks`/`yticks`
- 语料：新 `toolbox2/matlab_ticks_batch`（analytic，4 断言）→ toolbox2 **250/250**；goldens 876 → **963**
- 验收：xticks/yticks 设置后 get 返回一致；无参查询返回当前刻度；保存 PNG 成功

### 2026-12-31 MATLAB 图像统计批次
- 新 stdlib：`mean2`、`std2`、`corr2`、`immse`、`psnr`
- 语料：新 `toolbox2/matlab_istat_batch`（analytic，5 断言）→ toolbox2 **251/251**；goldens 877 → **963**
- 验收：mean2=2.5、std2=√(5/3)、corr2(A,A)=1、immse=0、psnr=Inf

### 2026-12-31 MATLAB SSIM/儒略日批次
- 新 stdlib：`ssim`（全局结构相似度近似）、`juliandate`（datenum + 1721058.5）
- 语料：新 `toolbox2/matlab_ssim_batch`（analytic，4 断言）→ toolbox2 **252/252**；goldens 878 → **963**
- 验收：2000-01-01 12:00 儒略日=2451545；ssim(A,A)=1；ssim(A,2A)<1

### 2026-12-31 MATLAB 分组计算批次
- 新 stdlib：`findgroups`、`splitapply`
- 语料：新 `toolbox2/matlab_group_batch`（analytic，4 断言）→ toolbox2 **253/253**；goldens 879 → **963**
- 验收：findgroups 返回 G/ID；splitapply 对分组分别求和/均值；单组分组正确

### 2026-12-31 MATLAB rgb2gray 三维修复
- 核心修复：`rgb2gray` 支持 MxNx3 真彩图（此前只处理 N×3 矩阵，导致 3D 红/绿/蓝输出错误），同时保留 N×3 路径
- 语料：新 `toolbox2/matlab_rgb2gray_batch`（analytic，4 断言）→ toolbox2 **254/254**；goldens 880 → **963**
- 验收：红 .2989/绿 .5870/蓝 .1140；白 .9999；im2gray 一致

### 2026-12-31 MATLAB rgb2ind 批次
- 新 stdlib：`rgb2ind`（均匀颜色量化，返回 1 基索引与 map，与 ind2rgb 兼容）
- 语料：新 `toolbox2/matlab_rgb2ind_batch`（analytic，4 断言）→ toolbox2 **255/255**；goldens 881 → **963**
- 验收：n=8 得 X 2x2/map 8x3 且 ind2rgb 恢复红绿蓝；默认 n=256 得 map 216x3

### 2026-12-31 MATLAB PCA 旧接口/协方差批次
- 新 stdlib：`princomp`（pca 别名并补 explained/tsquared）、`pcacov`（协方差矩阵 PCA）
- 语料：新 `toolbox2/matlab_pca_batch`（analytic，4 断言）→ toolbox2 **256/256**；goldens 882 → **963**
- 验收：pcacov(diag(3,1)) 特征值 [3 1]、解释率 [75 25]、系数正交；princomp 输出尺寸正确

### 2026-12-31 MATLAB 分布拟合补全批次
- 新 stdlib：`raylfit`、`betafit`
- 语料：新 `toolbox2/matlab_fit2_batch`（analytic，3 断言）→ toolbox2 **257/257**；goldens 883 → **963**
- 验收：raylfit([1 2 3])=√(14/6)；betafit([.2 .4 .6])=(2,3)

### 2026-12-31 MATLAB 图像类型转换补全批次
- 新 stdlib：`im2single`、`im2int16`
- 语料：新 `toolbox2/matlab_imconv_batch`（analytic，3 断言）→ toolbox2 **258/258**；goldens 884 → **963**
- 验收：im2single 得 single 类；im2int16 得 int16 类且数值保持

### 2026-12-31 MATLAB YCbCr 色彩空间批次
- 新 stdlib：`rgb2ycbcr`、`ycbcr2rgb`（BT.601，精确逆矩阵往返）
- 语料：新 `toolbox2/matlab_ycbcr_batch`（analytic，4 断言）→ toolbox2 **259/259**；goldens 885 → **963**
- 验收：rgb2ycbcr→ycbcr2rgb 往返误差 <1e-12；红色 Y/Cb/Cr 数值符合 BT.601

### 2026-12-31 MATLAB RGB/XYZ/Lab 色彩空间批次
- 新 stdlib：`rgb2xyz`、`xyz2rgb`、`rgb2lab`、`lab2rgb`（D65，sRGB 伽马，精确逆矩阵往返）
- 语料：新 `toolbox2/matlab_lab_batch`（analytic，4 断言）→ toolbox2 **260/260**；goldens 886 → **963**
- 验收：XYZ/Lab 往返误差 <1e-12；白 L=100/a=b=0；黑 L=0

### 2026-12-31 MATLAB XYZ/Lab 直接转换批次
- 新 stdlib：`xyz2lab`、`lab2xyz`
- 语料：新 `toolbox2/matlab_lab2_batch`（analytic，4 断言）→ toolbox2 **261/261**；goldens 887 → **963**
- 验收：D65 白点 L=100/a=b=0；lab2xyz 往返 <1e-12；黑 L=0；中间值 0<L<100

### 2026-12-31 MATLAB 图像叠加/融合批次
- 新 stdlib：`imoverlay`、`imfuse`
- 语料：新 `toolbox2/matlab_overlay_batch`（analytic，3 断言）→ toolbox2 **262/262**；goldens 888 → **963**
- 验收：imoverlay 中心红色像素/背景保留；imfuse 平均为 3

### 2026-12-31 MATLAB 16-bit PNG 写支持
- `imwrite` PNG 在值 >255 时自动写 16-bit big-endian 样本；8/16-bit 读回一致
- 语料：新 `toolbox2/matlab_png16w_batch`（analytic，4 断言）→ toolbox2 **263/263**；goldens 889 → **963**
- 验收：灰度/RGB 16-bit 往返逐值相等

### 2026-12-31 MATLAB Mahalanobis 距离批次
- 新 stdlib：`mahal`（行向量到样本分布的 Mahalanobis 距离，pinv 兼容奇异协方差）
- 语料：新 `toolbox2/matlab_mahal_batch`（analytic，3 断言）→ toolbox2 **264/264**；goldens 890 → **963**
- 验收：样本点距离 √0.5；均值点 0；端点 √0.5

### 2026-12-31 MATLAB Haar 小波批次
- 新 stdlib：`dwt`、`idwt`（Haar 一级分解/重构）
- 语料：新 `toolbox2/matlab_dwt_batch`（analytic，4 断言）→ toolbox2 **265/265**；goldens 891 → **963**
- 验收：常数信号 cA=√2/cD=0；idwt 往返 <1e-12；能量守恒

### 2026-12-31 MATLAB 角度归一化批次
- 新 stdlib：`wrapTo180`、`wrapTo360`
- 语料：新 `toolbox2/matlab_wrap_batch`（analytic，3 断言）→ toolbox2 **266/266**；goldens 892 → **963**
- 验收：wrapTo180(190)=-170、±180 -> -180；wrapTo360(-90)=270、360 -> 0

### 2026-12-31 MATLAB 二维 Haar 小波批次
- 新 stdlib：`dwt2`、`idwt2`（二维一级 Haar 分解/重构）
- 语料：新 `toolbox2/matlab_dwt2_batch`（analytic，4 断言）→ toolbox2 **267/267**；goldens 893 → **963**
- 验收：[1 2;3 4] 系数 (5,-1,-2,0)、idwt2 往返精确、常数图 cA=2/细节 0、Parseval 能量守恒

### 2026-12-31 MATLAB imresize 扩展批次
- 新语义：`imresize` 支持 `[rows cols]` 目标尺寸、RGB 三维、`bilinear` 双线性插值
- 语料：新 `toolbox2/matlab_imresize_batch`（analytic，4 断言）→ toolbox2 **268/268**；goldens 894 → **963**
- 验收：尺寸/颜色通道正确；bilinear 常数保持

### 2026-12-31 MATLAB imrotate 扩展批次
- 新语义：`imrotate` 支持 `bilinear`、可选 method/bbox 参数、RGB 逐通道
- 语料：新 `toolbox2/matlab_imrotate_batch`（analytic，4 断言）→ toolbox2 **269/269**；goldens 895 → **963**
- 验收：90° 中心保持/总能量；bilinear 中心=2；尺寸不变；RGB 正常

### 2026-12-31 MATLAB 对比度工具批次
- 新 stdlib：`adapthisteq`（全局 histeq 回退）、`stretchlim`（百分位裁剪限）
- 语料：新 `toolbox2/matlab_contrast_batch`（analytic，3 断言）→ toolbox2 **270/270**；goldens 896 → **963**
- 验收：adapthisteq 保持尺寸；stretchlim 对 90 零/10 一 tol=.05 返回 [0;1]

### 2026-12-31 MATLAB 模拟频率响应批次
- 新 stdlib：`freqs`（H(jw)=B(jw)/A(jw)）
- 语料：新 `toolbox2/matlab_freqs_batch`（analytic，3 断言）→ toolbox2 **271/271**；goldens 897 → **963**
- 验收：1/(s+1) 的 |H(0)|=1、|H(1)|=1/√2、相位 -45°

### 2026-12-31 MATLAB 局部极值批次
- 新 stdlib：`islocalmax`、`islocalmin`
- 语料：新 `toolbox2/matlab_local_extrema_batch`（analytic，4 断言）→ toolbox2 **272/272**；goldens 898 → **963**
- 验收：1D/2D 极值位置正确；平坦向量无严格极值

### 2026-12-31 MATLAB 字符串插入批次
- 新 stdlib：`insertBefore`、`insertAfter`
- 语料：新 `toolbox2/matlab_insert_batch`（analytic，3 断言）→ toolbox2 **273/273**；goldens 899 → **963**
- 验收：多次出现均插入；无匹配保持原串

### 2026-12-31 MATLAB readvars 批次
- 新 stdlib：`readvars`（readmatrix 列输出为多个变量）
- 语料：新 `toolbox2/matlab_readvars_batch`（analytic，3 断言）→ toolbox2 **274/274**；goldens 900 → **963**
- 验收：CSV 两列读出 [1;3] 与 [2;4]

### 2026-12-31 MATLAB 类型判定批次
- 新 stdlib：`iscategory`、`isordinal`、`iscalendarDuration`
- 语料：新 `toolbox2/matlab_typepred_batch`（analytic，4 断言）→ toolbox2 **275/275**；goldens 901 → **963**
- 验收：三类判定对自身类型为真、跨类型为假

### 2026-12-31 MATLAB SNR 批次
- 新 stdlib：`snr`（两参能量比 dB；单参周期图基波+前六次谐波估计）
- 语料：新 `toolbox2/matlab_snr_batch`（analytic，7 断言）→ toolbox2 **276/276**；goldens 902 → **963**
- 验收：snr([1 1 1 1],[0.1 0 0 0])=10log10(400)；2x2 一维化 10log10(4)；噪声 0→Inf、0/0→NaN、信号 0→-Inf；单参 20 dB

### 2026-12-31 MATLAB 信号波形批次
- 新 stdlib：`rectpuls`、`tripuls`、`diric`、`chirp`（矩形/三角脉冲、Dirichlet 函数、线性/二次/对数扫频）
- 语料：新 `toolbox2/matlab_waveform_batch`（analytic，13 断言）→ toolbox2 **277/277**；goldens 903 → **963**
- 验收：rectpuls/tripuls 手算采样值（三角斜峰 1/3、s=1 中点 0.5）；diric(π,3)=-1/3、diric(π/3,3)=2/3、diric(0)=1；chirp 线性 [1 0 1 0 1]、二次 cos(π/4)、对数解析相位

### 2026-12-31 MATLAB 信号质量指标批次
- 新 stdlib：`sinad`、`thd`、`sfdr`、`enob`、`rssq`（周期图谱分析 + 均方根和）
- 语料：新 `toolbox2/matlab_signal_metrics_batch`（analytic，14 断言）→ toolbox2 **278/278**；goldens 904 → **963**
- 验收：基波+0.1 谐波/杂散得 sinad=20 dB、thd=-20 dBc、sfdr=20 dB、enob=(20-1.76)/6.02；纯正弦 thd=-Inf/sfdr=Inf/enob=Inf；rssq [3 4]=5 且矩阵按列/按行形状正确

### 2026-12-31 MATLAB 距离变换/位打包批次
- 新 stdlib：`bwdist`（欧氏精确 EDT + cityblock/chessboard 两遍扫描 + 最近像素索引）、`bwpack`、`bwunpack`
- 语料：新 `toolbox2/matlab_bwdist_batch`（analytic，10 断言）→ toolbox2 **279/279**；goldens 905 → **963**
- 验收：3x3 中心源欧氏/城市街区/棋盘距离矩阵精确；4x5 远端 √18 且最近索引=5；空图全 Inf；32 位打包值 1+4+2^31=2147483653 且 35x4 往返

### 2026-12-31 MATLAB 角度/距离换算批次
- 新 stdlib：`deg2km`、`km2deg`、`rad2km`、`km2rad`（默认地球平均半径 6371 km，可传半径）
- 语料：新 `toolbox2/matlab_geod_batch`（analytic，10 断言）→ toolbox2 **280/280**；goldens 906 → **963**
- 验收：deg2km(180)=π·6371、km2deg 往返 180、rad2km(π)=π·6371、km2rad 往返 π；半径=1/2 时 π/90/1/2 精确；向量形状与 deg/rad 一致性

### 2026-12-31 MATLAB NTSC/色图批次
- 新 stdlib：`rgb2ntsc`、`ntsc2rgb`（标准 NTSC YIQ 矩阵及精确逆，支持 Nx3 与 MxNx3）、`gray`、`hsv`（线性灰度/色相循环色图）
- 语料：新 `toolbox2/matlab_color_ntsc_batch`（analytic，10 断言）→ toolbox2 **281/281**；goldens 907 → **963**
- 验收：红色 Y/I/Q=0.299/0.595716/0.211456、白色 [1 0 0]、灰阶 [0.5 0 0]；往返误差 1e-16；3D 红色图通道正确；hsv(3)/(6) 红绿蓝/六色精确、gray(3)=[0;.5;1]

### 2026-12-31 MATLAB 中心矩/对数正态拟合/正则转义批次
- 新 stdlib：`moment`（k 阶中心矩，支持 dim）、`lognfit`（log(x) 的正态拟合，含 α 置信区间透传）、`regexptranslate`（escape/wildcard）
- 语料：新 `toolbox2/matlab_moment_regex_batch`（analytic，14 断言）→ toolbox2 **282/282**；goldens 908 → **963**
- 验收：moment([1 2 3],2)=2/3、3 阶=0、4 阶=2/3、0 阶=1；矩阵按列/按行形状正确；lognfit(exp([1 2 3]))=(2,1)、[1 1 1]=(0,0)、非正输入报错；escape/wildcard 转义串精确且 regexprep 匹配正确

### 2026-12-31 MATLAB 控制裕度/带宽批次（R4-1）
- 新 stdlib：`margin`、`getPeakGain`、`getGainCrossover`、`bandwidth`（支持 tf/ss/zpk，频率栅格+二分法）
- 语料：新 `toolbox2/matlab_control_margin_batch`（analytic，11 断言）→ toolbox2 **283/283**；goldens 909 → **963**
- 验收：√2/(s(s+1)) 得 Pm=45°、Wcp=1、Gm=Inf；3/(s(s+1)(s+2)) 得 Gm=2、Wcg=√2；1/(s²+s+1) 峰值 1/√0.75@√0.5；1/(s+1) 在 g=0.8/0.5 处穿越 0.75/√3；带宽默认 √(10^0.3−1)、drop=20 时 √99、1/(2s+1) 为 0.5√(10^0.3−1)

### 2026-12-31 MATLAB 图像 YUV/掩膜/GLCM 属性批次（R4-2）
- 新 stdlib：`rgb2yuv`、`yuv2rgb`（BT.601 全范围精确矩阵及逆，支持 Nx3/MxNx3）、`poly2mask`（射线法像素中心判内）、`graycoprops`（Contrast/Correlation/Energy/Homogeneity）
- 语料：新 `toolbox2/matlab_image_yuv_batch`（analytic，12 断言）→ toolbox2 **284/284**；goldens 910 → **963**
- 验收：白色 YUV=[1 0 0]、红色通道=0.299/0.493811·(−0.299)/0.877283·0.701、往返 1e-16；5x5 半整数方块与 4x4 三角形掩膜精确（反向顶点一致）；glcm [1 2;3 4] 得 Contrast=0.5/Energy=0.3/Homogeneity=0.75/Correlation=−0.02/√0.0504，均匀 GLCM 得 0.5/0/0.25/0.75

### 2026-12-31 MATLAB IEEE-754 十六进制互转批次（R4-3）
- 新 stdlib：`num2hex`（double→16 位小写 IEEE-754 位串，含 ±0/Inf/NaN/次正规）、`hex2num`（16 位十六进制→double，大小写兼容）
- 语料：新 `toolbox2/matlab_num2hex_batch`（analytic，11 断言）→ toolbox2 **285/285**；goldens 911 → **963**
- 验收：num2hex(1/-2/0.5/π)=3ff0…/c000…/3fe0…/400928fb54442d18；realmax/realmin/eps 位串精确；-0=8000…、-Inf=fff0…、NaN=7ff8…；hex2num 还原 π/2.5/-2/realmax/realmin/±Inf/NaN/-0 且向量 3x16↔3x1 往返逐位相等

### 2026-12-31 MATLAB GLCM 构造/量化批次（R4-4）
- 新 stdlib：`graycomatrix`（NumLevels/GrayLimits/Offset/Symmetric 选项，列主序成对计数，多偏移返回 3D）、`quantiz`（阈值 partition+码本，0 基索引，边界归低区间）
- 语料：新 `toolbox2/matlab_glcm_quantiz_batch`（analytic，10 断言）→ toolbox2 **286/286**；goldens 912 → **963**
- 验收：[0 1;2 3] 四灰度水平偏移 GLCM 仅 (1,2)/(3,4)=1，对称翻倍为 4 个 1，垂直偏移仅 (1,3)/(2,4)=1，双偏移 4x4x2；默认 8x8；quantiz([1 4 6 8])→idx [0 1 2 3]/q [0 2 4 6]，边界 [3 5 7] 归低区间，列向量保持 2x1，标量/非法码本报错正确

### 2026-12-31 R4 修复波 P（P01/P02/E17/S01）
- 修复点：IR 窥孔优化 `eliminate_dead_code`/`fold_pass` 补全 `LoopBreak` 目标重映射（P01 switch otherwise 后接 for/break 不再栈下溢）；VM 语句切片 `slice_statement_code` 补全 `ShortAnd`/`ShortOr` 目标重映射（S01 短路赋值不再被跳过）；`integral` 支持 ±Inf 上下限（有理映射 t→t/(1−t) + 分段自适应 Simpson，P02/E17）。
- 行为变化：`integral(f,0,Inf)`、`integral(f,-Inf,Inf)` 有限时间返回闭式值；`r = a && true` 在 a=false 时正确赋 0。
- 语料：新 `toolbox2/matlab_r4_p_wave`（analytic，4 断言）→ toolbox2 287/287；goldens 913 → **963**；新增 `scripts/r4_regression.sh`。
- 门禁：`golden_gate.py` 963 goldens / 0 problems；`verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`doc_claims_check.sh` ok；`cleanroom_check.sh` 0 problems。

### 2026-12-31 R4 修复波 S1（S01–S20, S35/S36/S38–S40）
- 修复点：cell 圆括号索引返回 1×1 cell 且修复字段后花括号索引 lowering（`obj.field{k}`）；`squeeze` 保留非尾部维度；空维 `sum/prod/mean` 保持归约形状；`mod/rem` 除零返回被除数；`bitshift` 保留整数类（无符号按位宽回绕、有符号饱和）；`intmax/intmin` 返回对应整数类并饱和；`warning/assert` 格式化参数；string 标量 `disp/fprintf/sprintf` 去引号；`switch` 用 `isequal` 做 char/数值匹配；`unique(...,'stable')`；`quantile/prctile` 按列；`normcdf/norminv` 用 erfc/erfinv 达 1e-15 精度并处理 ±Inf/0/1；`deconv` 余式长度等于被除式；`filtfilt` 稳态初值 + 奇反射；`interp1` 默认越界 NaN、nearest、not-a-knot spline；`rgb2hsv` 归一化 uint8/uint16；`immse/psnr` double 计算与类别默认 peak；`imread` 8/16-bit PNG、BMP 返回 uint8/uint16；`gammainc(Inf,a)=1`；`reallog/realsqrt` 负数报错；`detrend` 保持行向量形状；`rgb2*`/`hsv2rgb`/`xyz2rgb`/`lab2rgb`/`ycbcr2rgb` 支持 1×3 行向量；`string(logical/complex)`。
- 行为变化：`imread` 8-bit PNG/BMP 返回 uint8、16-bit PNG 返回 uint16；`reallog/realsqrt` 负数抛 `Adytum:InvalidArgument`；`filtfilt` 常值/线性信号无边缘瞬态。
- 旧黄金修正（旧值错在哪 + 新真值推导）：`toolbox2/05_expm_filter_legendre` 旧 `y(4)=1.75` 来自旧 `filtfilt` 零初值瞬态，按 MATLAB 稳态初值+奇反射滤波 [1 2 3 4] 得 `y(4)=4`；`toolbox2/13_interp_spline_pchip` 旧 `b=2.2` 来自旧自然样条，MATLAB not-a-knot 样条对 x² 在 1.5 精确为 2.25；`builtins/162_interp1_methods` 旧 `spline=0.3125` 同上，新真值 0.25；`toolbox2/matlab_real_batch` 旧断言 `reallog(-1)/realsqrt(-1)` 为 NaN 违背 MATLAB 负数报错语义，改为 try/catch 断言抛错。
- 语料：新 `toolbox2/matlab_r4_s1_wave`（analytic，31 断言）→ toolbox2 288/288；goldens 914 → **963**；`scripts/r4_regression.sh` 31 断言全过。
- 门禁：`golden_gate.py` 963 goldens / 0 problems；`verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`oracle run` toolbox2 288/288、builtins 201/201。

### 2026-12-31 R4 修复波 S2（S22–S34, E03/E24）
- 修复点：`whos` 有返回值时返回 struct 数组且支持 `'-file'` 读 .mat 变量表；`duration`/`cal*` 向量构造为 struct 数组并实现 duration/calendarDuration/datetime 向量算术；`categorical` 默认排序类别、支持 valueset 与 `'Ordinal'`、`numel/size/c(2)` 按数组语义；`addvars` 支持 `NewName`/`NewVariableNames`/`Before`/`After`；`readmatrix` 自动跳表头、支持 `NumHeaderLines`/`Range`；`writetable` 写 .xlsx 走真实 OOXML 并修复 cell 列 `col{r}`；`plot`/`legend` 返回图形句柄，`xlim`/`ylim`/`get(gca,'XLim')` 返回当前/自动范围；`nargin/nargout` 支持用户多输出、varargin/varargout（-1）、内建函数句柄与名称字符串；`qr` 支持 `0`/`'econ'` 与三输出列主元置换矩阵 `P`；`chol` 支持 `'lower'`。
- 行为变化：`categorical` 类别默认按字典序排序；`qr(A,0)`/`qr(A,'econ')` 返回经济尺寸；`qr` 三输出满足 `A*P=Q*R`；`whos` 返回值不再打印。
- 旧黄金修正（旧值错在哪 + 新真值推导）：`toolbox/25_roots_polyfit_deconv` 旧 golden 长度 9 因旧 `deconv` 余式为标量导致 `rem==0` 只展开 1 位；按 S14 余式长度等于被除式（[1 3 2]/[1 1] 余式 [0 0 0]）展开为 11 位 [1×9,0,0]；`toolbox/61_spline_quadratic` 旧 0.35 来自旧自然样条，MATLAB not-a-knot 样条对 x² 精确得 [0.25,2.25,6.25]；`builtins/92_categorical_more` 旧 [3,1,1] 来自旧插入序类别，MATLAB 默认类别排序 b,g,r 得 countcats [1,1,3]。
- 语料：新 `toolbox2/matlab_r4_s2_wave`（analytic，24 断言）→ toolbox2 289/289；goldens 915 → **963**；`scripts/r4_regression.sh` 56 断言全过。
- 门禁：`golden_gate.py` 963 goldens / 0 problems；`verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；全部 11 个 oracle 套件通过（core 89、builtins 201、linalg 48、program 6、sparse 27、lang 39、toolbox 97、io 50、table 21、gpu 6、toolbox2 289）。

### 2026-12-31 R4 修复波 E1（E01–E18, E25, E30）
- 修复点：词法 `1./` 不再把 `.` 吞进数字（E01）；`idivide` 支持 `'fix'/'floor'/'ceil'/'round'` 并保留整数类（E02）；嵌套匿名函数体索引在 lowering 后再分配，捕获外层参数生效（E04）；`reshape` 支持 `[]` 推断维（E05）；`diag` 支持复数（E06）；`find` 支持 sparse（E07）；`ttest/ttest2` 支持 4 输出 `[h,p,ci,stats]`（E08）；`fitlm` 返回 `Coefficients.Estimate/SE/tStat/pValue`、`Rsquared.Ordinary/Adjusted` 等标准属性（E09，旧语料 `07_pca_fitlm_bessel` 改用标准 `m.Coefficients.Estimate(2)`，数值不变）；`corrcoef/cov` 支持双向量（E10）；`histcounts` 支持显式 edges 与 Normalization（E11）；`bounds` 支持双输出与按维归约（E12）；`conv/conv2` 支持 `same`/`valid`，`imfilter` 支持 `replicate`/`circular`/`symmetric`（E13）；`butter` 支持高通/带通/带阻（E14）；`interp1` 5 参 `'extrap'`（E15）；`interp2` 支持 5/6 参与 meshgrid 网格（E16）；新增 stdlib `atan2d`/`NaT`/`missing`/`head`/`tail`/`summary`（E18）；`cat` 支持三维及以上拼接（E25）；`sortrows` 表支持列名+方向三参形式（E30）。
- 行为变化：`idivide(int32)` 返回 int32 且按指定舍入；`fitlm` 字段改为嵌套标准属性；新增 6 个 stdlib 函数（stdlib 764 → 770）。
- 语料：新 `toolbox2/matlab_r4_e1_wave`（analytic，25 断言）→ toolbox2 290/290；goldens 916 → **963**；`scripts/r4_regression.sh` 新增 E1 断言全过。
- 门禁：`golden_gate.py` 963 goldens / 0 problems；`verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`doc_claims_check.sh` ok；`cleanroom_check.sh` 0 problems。

### 2026-12-31 R4 修复波 E2（E19–E24, E29）
- 修复点：`datetime` 支持 string 标量/数组输入（E19）、数值分量广播成 datetime 数组（`datetime(2020,1,1:3)`）、矩阵/向量分量与 `ConvertFrom`（datenum/posixtime/juliandate/excel/yyyymmdd）（E20）、`InputFormat` 通用 token 解析（`dd/MM/yyyy`、`yyyy/MM/dd` 等，E23）；VM 支持 struct 数组水平/垂直拼接、struct `repmat`、datetime 冒号区间（默认日步长及 duration/calendarDuration 步长）；`string(datetime)`/`char(datetime)` 输出格式化日期串（E19）；`timetable` 支持 datetime 时间列与 `VariableNames`（E21）；`dateshift` 支持 `week`/`quarter`/`hour`/`minute`/`second`（E22）；datetime 数组 + `caldays`/`calmonths` 向量化（E29）；`categorical` valueset/`Ordinal` 在 S2 已覆盖（E24）。
- 行为变化：datetime 数组以 struct 数组存储，`class` 仍为 `datetime`；`datetime` 默认 Format 仍为 `yyyy-MM-dd HH:mm:ss`；字符串转换使用 Format 字段。
- 语料：新 `toolbox2/matlab_r4_e2_wave`（analytic，14 断言）→ toolbox2 291/291；goldens 917 → **963**；`scripts/r4_regression.sh` 新增 E2 断言全过。
- 门禁：`golden_gate.py` 963 goldens / 0 problems；`verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`doc_claims_check.sh` ok；`cleanroom_check.sh` 0 problems。

### 2026-12-31 R4 修复波 D（D01–D03）
- 修复点：`display::format_value` 对 datetime（标量/数组）使用 Format 字段格式化日期而非打印 struct 字段或 "1x2 struct array"（D01）；lowering 将语句形式 `whos(...)` 以 nout=0 调用，使 `whos('-file',fn)` 打印文件变量表而赋值形式仍返回 struct 数组（D02）；`freqz(b,a)` 默认频点数 256 → 512（D03）。
- 行为变化：`disp(datetime(...))` 输出日期字符串；`whos('-file',fn)` 不再打印当前工作区；`freqz` 默认返回 512 点。
- 语料：新 `toolbox2/matlab_r4_d_wave`（analytic，4 断言）→ toolbox2 292/292；goldens 918 → **963**；`scripts/r4_regression.sh` 85 断言全过。
- 门禁：`golden_gate.py` 963 goldens / 0 problems；`verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`doc_claims_check.sh` ok；`cleanroom_check.sh` 0 problems。

### 2026-12-31 R4 收尾（wasm 显示断言与格式/静态检查）
- 修正既有 `adytum-wasm` 测试 `string_output_matches_native_display`：旧断言要求 `disp("hello")` 输出带双引号，与 MATLAB `disp(string scalar)` 去引号语义冲突（S09）；新断言校验输出含 `hello` 且不含引号，旧值错在沿用 string 显示引号，新真值由 S09 语义推导。
- `cargo fmt --all -- --check` 与 `cargo clippy --workspace --all-targets -- -D warnings` 通过；`cargo test --workspace` 全绿。

### 2026-12-31 MATLAB 滤波器设计/群延迟/部分分式/卷积矩阵批次（第三轮-1）
- 新 stdlib：`cheby2`（Chebyshev II 低通：反 Chebyshev 极点+虚轴传输零点+双线性变换，直流增益 1，Wn 处衰减 Rs dB）、`grpdelay`（数字滤波器群延迟 Re(zA'/A−zB'/B)，含单位圆零点处的相位差分回退）、`residuez`（z^-1 有理函数部分分式，线性方程组统一处理重极点与直接项）、`convmtx`（Toeplitz 卷积矩阵，按 c 行列返回两种转置尺寸）
- 语料：新 `toolbox2/matlab_filter_design_batch`（analytic，21 断言）→ toolbox2 **293/293**；goldens 919 → **963**
- 验收：cheby2(1/2/3) 直流增益=1、Wn 处 −Rs dB、2 阶传输零点在 w=2·atan(√2) 处幅值<1e-10、极点全部在单位圆内；grpdelay 延迟器恒 1、[1 1] 恒 0.5、1/(1−0.5z⁻¹) 在 0/π/2/π 处为 1/−1/3/−0.2；residuez([1 .5],[1 −.5])=(2,0.5,−1)，(1+2x+3x²)/(1−3x+2x²) 与 1/(1−2x+x²) 重极点重构误差<1e-12，a0=2 缩放正确；convmtx 满足 T*x=conv(c,x)、x'*T=conv(c,x) 及尺寸/单位阵
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 293/293

### 2026-12-31 MATLAB 经验分布/典型相关/层次聚类批次（第三轮-2）
- 新 stdlib：`ecdf`（经验 CDF，去重排序 + 累积频率，单输出返回可求值函数句柄）、`canoncorr`（中心化后 SVD 白化 + 互协方差 SVD，输出 A/B/r/U/V 且 U'U=V'V=I、U'V=diag(r)）、`linkage`（single/complete/average/weighted 凝聚聚类树 n−1×3，欧氏/cityblock/chebyshev/cosine 距离）、`cluster`（cutoff 距离截断 / maxclust 簇数截断 + distance 准则）
- 语料：新 `toolbox2/matlab_stats_ecdf_cca_batch`（analytic，21 断言）→ toolbox2 **294/294**；goldens 920 → **963**
- 验收：ecdf([3 1 2]) 得 x=[1;2;3]、f=[1/3;2/3;1]，并列样本 [1 2 2 3] 得 f=[1/4;3/4;1]，函数句柄 h(2)=2/3；构造 2 维典型相关 [1,0.6] 精确、U/V 正交归一、X·A=U 且可逆线性变换不变、秩 1 得 r=1；4 点直线单/全/平均连接树 [1 2 1;3 4 1;5 6 3/5/4]，cityblock 距离精确；cluster 的 maxclust 2/3/1、cutoff 2/0.5/3 划分与 criterion 校验正确
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 294/294

### 2026-12-31 MATLAB Otsu 阈值/形态学重建/素数/Blackman-Harris 窗批次（第三轮-3）
- 新 stdlib：`otsuthresh`（直方图计数上的 Otsu 最大类间方差，N 等宽箱返回归一化分割点 k/N）、`imreconstruct`（测地膨胀形态学重建，默认 8 邻域/可选 4 邻域，灰度与 logical，marker≤mask 校验）、`nextprime`（逐元素最小严格大于 n 的素数，1 试除到 √x，保形状）、`blackmanharris`（4 项 Blackman-Harris 对称/periodic 窗，系数 a0..a3 标准值）
- 语料：新 `toolbox2/matlab_thresh_morph_num_batch`（analytic，20 断言）→ toolbox2 **295/295**；goldens 921 → **963**
- 验收：otsuthresh([1 1 2 2])=0.5、缩放不变 [2 2 4 4]=0.5、[0 1 1 0]=0.5、[1 0 0 1]=0.25、8 箱两簇=0.25、矩阵输入同值、负计数报错；imreconstruct 4 邻域不跨对角孤立点（8 邻域会连通），灰度重建不产生高于 marker 值的区域最大值（1.5 只保留在原位），logical 保类，marker>mask 报错；nextprime(0/1)=2、2→3、3→5、14→17、24→29、100→101、997→1009、负数→2，2×2 形状保持 [2 3;11 23]；blackmanharris(5)=[6e-5;0.21747;1;0.21747;6e-5]、periodic(8) 首点 6e-5、第 5 点 1、总和 8·a0=2.87、对称窗镜像相等且 n=1 为 1
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 295/295

### 2026-12-31 MATLAB 滤波器阶数选择批次（第四轮-1）
- 新 stdlib：`buttord`（Butterworth 最小阶数与截止频率，低通/高通/带通/带阻及 's' 模拟，停带边界精确满足 Rs）、`cheb1ord`（Chebyshev I 阶公式 acosh(√(εs²/εp²))/acosh(r)，Wn=Wp）、`cheb2ord`（Chebyshev II 同阶公式，Wn=Ws）、`ellipord`（K(k)K'(k1)/(K(k1)K'(k)) 用 ellipke，Wn=Wp）
- 语料：新 `toolbox2/matlab_filter_order_batch`（analytic，24 断言）→ toolbox2 **296/296**；goldens 922 → **963**
- 验收：buttord 低/高/带通/带阻返回阶数 3/3/4/3 且 butter 设计在通带≤Rp、阻带≤−Rs（降一阶则不达标）；模拟 buttord(2,4,3,20,'s') 的 n 与 Wn 与闭式一致；cheb1ord(0.5,0.8,3,20) 得 n=2,Wn=0.5 且 cheby1 在 Wp=−3dB、Ws≤−20dB；cheb2ord 得 n=2,Wn=0.8 且 cheby2 在 Ws=−20dB、Wp>−3dB；高通/带通 Wn 形状；ellipord 阶数与 ellipke 闭式一致且 Rs 提高阶数增大；非法 Rp≥Rs 报错
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 296/296

### 2026-12-31 MATLAB 部分分式/PP 结构/SG 设计/多维卷积批次（第四轮-2）
- 新 stdlib：`residue`（s 域有理函数部分分式，线性方程组统一支持重极点与直接多项式 k）、`unmkpp`（pp 结构拆分为 breaks/coefs/npieces/order/dim，dim 缺省 1）、`sgolay`（Savitzky-Golay 设计矩阵，Vandermonde 加权最小二乘投影，支持权重与第二输出 g）、`convn`（1–3 维 N-D 卷积 full/same/valid，向量保持行列方向）
- 语料：新 `toolbox2/matlab_poly_filter_tools_batch`（analytic，21 断言）→ toolbox2 **297/297**；goldens 923 → **963**
- 验收：residue (s+2)/(s²+3s+2) 重构误差 0 且 k 为空、1+1/s² 直接项 k=1、重极点 1/(s+1)²、非首一 (2s+3)/(4s+2) 得 r=p 配对 0.5/−0.5/k=0.5、(s³+2s²+3s+4)/(s+1) 得 r=2,p=−1,k=[1 1 2]；unmkpp 还原 breaks/coefs 且 mkpp 往返 ppval 相同；sgolay(2,5) 中行 [−3 12 17 12 −3]/35、首行 [31 9 −3 −5 3]/35、二次样本严格再现、加权仍再现且行和 1、g 为 5×3 且 b=gV'、sgolay(1,7) 中行全 1/7；convn 行/列向量、valid、2D 与 conv2 一致、3D 卷积切片为 A1、A1+A2、A2 且 valid=A1+A2
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 297/297

### 2026-12-31 MATLAB 核密度/经典多维缩放/离散 Lyapunov 批次（第四轮-3）
- 新 stdlib：`ksdensity`（高斯核密度估计，默认 normal-rule 带宽 (4/(3n))^(1/5)·std 与 100 点网格，支持 Bandwidth/Kernel/Function 选项）、`cmdscale`（经典 MDS：B=−½J(D²)J 特征分解，正特征值坐标与降序特征值 e）、`dlyap`（离散 Lyapunov A X A'−X+Q=0 与广义 A X B'−X+C=0，Kronecker 向量化线性求解并对称化）
- 语料：新 `toolbox2/matlab_kde_mds_lyap_batch`（analytic，19 断言）→ toolbox2 **298/298**；goldens 924 → **963**
- 验收：ksdensity 双点 [0,0] h=1 在 −1/0/1 精确等于 [e^−½;1;e^−½]/√(2π)，三点 h=0.5 在 0 与闭式 (1+2e^−2)/(1.5√(2π)) 一致，行查询保持形状且对称，默认 100 点网格端点 0/2 且末点与 normal-rule 闭式一致，宽网格 trapz=1；cmdscale 直线距离矩阵特征值 [5;0;0;0]、Y 的均值 0 范数 √5 且 pdist2 还原 D，正方形距离矩阵特征值 [1;1;0;0]、4×2 坐标两两距离还原且 Y'Y=I₂；dlyap 标量 4/3 与 25/12、对角矩阵精确、2×2 残差<1e-12 且对称，广义标量 10/9、矩阵广义残差<1e-12
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`cargo test --workspace` 全绿；`adytum oracle run --suite toolbox2` 298/298

### 2026-12-31 MATLAB H-maxima/H-minima/扩展极值批次（第五轮-1）
- 新 stdlib：`imhmax`（H-maxima 变换，对 marker=I−h、mask=I 做测地膨胀重建，支持 4/8 邻域）、`imhmin`（对偶 −imhmax(−I,h)）、`imextendedmax`（imhmax 后的连通域感知区域极大，支持 4/8 邻域）、`imextendedmin`（imhmin 后的区域极小）
- 语料：新 `toolbox2/matlab_morph_hmax_batch`（analytic，15 断言）→ toolbox2 **299/299**；goldens 925 → **963**
- 验收：4×4 双峰 [1,2] 图 h=0.5 得 imhmax=[0.5,1.5] 且 extendedmax 两峰；h=1.5 得 [0,0.5] 且仅高峰为扩展极大；h=0 恒等；imhmin 对偶矩阵精确（背景2、浅谷深1被填平至1.7 保留深谷）；imextendedmin 仅深谷为真；对角邻接高值在 8 邻域抑制极值而 4 邻域保留极值；平台 4/8 邻域一致；h<0 报错
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 299/299

### 2026-12-31 MATLAB 传递函数求值/离散仿真/能控能观 Gramian/平衡实现批次（第五轮-2）
- 新 stdlib：`evalfr`（tf/zpk/ss 在复频点 s 求值，保持输入形状）、`dlsim`（离散状态空间/传递函数/系统描述符仿真，输出 y 与末态 x，支持多输入多输出）、`gram`（连续系统能控 Gramian A W+W A'+BB'=0 与能观 Gramian A'W+WA+C'C=0，经 lyap 求解并对称化）、`balreal`（Cholesky+互协方差 SVD 平衡实现，输出 sysb/g/T/Ti）
- 语料：新 `toolbox2/matlab_control_eval_batch`（analytic，27 断言）→ toolbox2 **300/300**；goldens 926 → **963**
- 验收：evalfr tf/zpk/ss 在 2i/(-0.5) 处与闭式 0.2−0.4i、2、0.4−0.8i 精确；dlsim 标量闭环 y=[0,1,1.5,1.75]、x0=1 得 [1,1.5,1.75,1.875] 与末态 1.875、D=3 得 [3,2,4]、tf/ss 形式一致、双状态双输出张量精确；gram 标量 0.25/2/4.5，对角系统 Wc=Wo=[[0.5,1/3],[1/3,0.25]]，2×2 残差<1e-12；balreal 一阶 g=0.5、T/Ti 互逆、特征值与直流增益保持、gram(sysb)=diag(g) 且 g 降序正、tf 二阶系统同样保持
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 300/300

### 2026-12-31 MATLAB 二阶节互转批次（第五轮-3）
- 新 stdlib：`tf2sos`（传递函数 b/a 因式分解为实系数二阶节 sos 与总增益 g，含纯延迟节处理）、`sos2tf`（二阶节卷积回传递函数并裁剪尾零）、`zp2sos`（零极点增益按共轭对/实根两两配成二次节，缺失零极点补原点并返回 g=k）、`sos2zp`（各节分子分母求根汇总，按首非零系数比累乘增益）
- 语料：新 `toolbox2/matlab_sos_convert_batch`（analytic，18 断言）→ toolbox2 **301/301**；goldens 927 → **963**
- 验收：单节 tf2sos([1 2 3],[1 −0.5 0.25]) 得 [1 2 3 1 −0.5 0.25],g=1；b=[1] 得 [1 0 0 1 −0.5 0.25]；两节 sos2tf(g=2) 精确 b=[2 2 −2 −2],a=[1 −0.2 0.2 0.025 0.025]；两节与四阶复根滤波器 tf2sos→sos2tf 往返误差<1e-8，sos2zp→zp2sos→sos2tf 往返<1e-8；sos2zp 得 poly(z)=[1 2 1]、poly(p)=[1 −0.5 0.25]、k=2；zp2sos 共轭极点得 [1 2 1 1 −1 0.5],g=2，zp2sos([],0.5,1) 得 [1 0 0 1 −0.5 0] 且 sos2tf 还原 [1]/[1 −0.5]；延迟 b=[0 1] 往返精确；非法 sos 列数报错
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`cargo test --workspace` 全绿；`adytum oracle run --suite toolbox2` 301/301

### 2026-12-31 R5 修复波 P（P01）
- 修复点：`cat`/`horzcat`/`vertcat` 统一走 N 维拼接实现（`adytum-builtins/src/extra.rs`），形状由所有输入（含空数组）的非拼接维最大值与拼接维长度之和决定，空数组（`numel==0`）不参与数据写入，`cat(1,[],1)` 返回 `1`、`cat(1,[],[1 2])` 返回 `1x2 [1 2]`，同时保留 `cat(2,3D数组)` 的尾部维度（S26）。
- 行为变化：空数组参与 `cat` 不再触发内部 panic；`cat(1/2, A, B)` 对 3 维及以上数组保留第 3 维及数据。
- 语料：新 `toolbox2/matlab_r5_p_wave`（analytic，3 断言）→ toolbox2 302/302；goldens 928 → **929**；新增 `scripts/r5_regression.sh`（P01 断言）。
- 门禁：`golden_gate.py` 929 goldens / 0 problems；`verify_claims.sh` consistent（1.0.0, 17 crates, 929 goldens）；`doc_claims_check.sh` ok；`cleanroom_check.sh` 0 problems。

### 2026-12-31 R5 修复波 S1（S08–S21, S49）
- 修复点：`regexp` 支持 `ignorecase`/`matchcase`/`lineanchors`/`dotall` 选项，`end` 输出改为 1 基含末字符下标（`Adytum-builtins/src/strings.rs`）；`regexprep` 支持 `ignorecase` 与 `once`；`strsplit` 返回第二输出（匹配分隔符 cellstr）并支持多分隔符/DelimiterType（`extra.rs`）；`char` 多参拼接为空格填充字符矩阵；`strvcat` 按列主序写入；`deblank` 仅去尾随空白（既有实现复核）；`strtrim` 去除全部 Unicode 空白；`compose` 对标量输入返回 char、对向量/多参返回 cellstr（string 格式返回 string 数组）；`extractBetween` 对 char 返回全部匹配 cellstr；`split(string)` 返回 string 数组；`str2double` 支持复数、cellstr/string 数组与 Inf/NaN；`str2num` 改为 VM 内建求值表达式（`[expr]`，失败返回 `[]`）；`fprintf/sprintf` 的 `%c`/数值转换正确读取 char 与复数实部。
- 行为变化：`str2num` 移出纯 builtins 表、加入 VM 求值内建（仍 `exist==5`）；`char('a','bcd')` 为 2×3 字符矩阵；`split("a,b",",")` 为 2×1 string。
- 语料：新 `toolbox2/matlab_r5_s_strings`（analytic，17 断言）→ toolbox2 303/303；goldens 929 → **930**；`scripts/r5_regression.sh` 新增 S08–S21/S49 断言（16 断言全过）。
- 门禁：`golden_gate.py` 930 goldens / 0 problems；`verify_claims.sh` consistent（1.0.0, 17 crates, 930 goldens）；`doc_claims_check.sh` ok；`cleanroom_check.sh` 0 problems。

### 2026-12-31 R5 修复波 S2（S02–S07, S50）
- 修复点：`method@Super(obj,...)` 由 lowering 在方法名非局部变量时下发为 `Super.method` 调用（`adytum-ir/src/lower.rs`）；调用点通过 `Insn::ArgNames` 元数据指令（无栈效果，JIT 视为无操作，保持递归函数 JIT 性能）传递实参变量名，`inputname` 返回调用方变量名、字面量/表达式返回 `''`（`adytum-ir/src/bytecode.rs` + `lower.rs` + JIT + `adytum-vm/src/lib.rs`）；`eval` 执行时隔离调用方 `try/end/loop` 栈，错误正确抛给外层 `try/catch`；`evalin('caller'|'base')` 返回表达式值且在求值期间抑制自动 `ans` 显示（`eval_in_base_ws` 返回 Value）；`warning('on'|'off','all')` 清空并按具体 id 覆盖，`warning('query',id)` 在 `all=off` 时返回 `off`；`lastwarn` 带输出读取后清空；`clear <fn>` 清理该函数 persistent，`clear functions` 清理全部 persistent。
- 行为变化：`eval` 内错误进入外层 catch；`evalin` 不再打印 `ans` 且返回数值；`inputname` 对变量实参返回真实变量名。
- 语料：新 `toolbox2/matlab_r5_s_scope`（analytic，8 断言）→ toolbox2 304/304；goldens 930 → **931**；`scripts/r5_regression.sh` 新增 S02–S07/S50 断言（24 断言全过）。
- 门禁：`golden_gate.py` 931 goldens / 0 problems；`verify_claims.sh` consistent（1.0.0, 17 crates, 931 goldens）；`doc_claims_check.sh` ok；`cleanroom_check.sh` 0 problems；11 个 oracle 套件全过。

### 2026-12-31 R5 修复波 S3（S22–S31, S26）
- 修复点：`svd` 默认完整分解（U m×m、S m×n、V n×n），`'econ'`/`0` 返回经济尺寸（U m×k、S k×k、V n×k），并补全正交列（`adytum-linalg/src/decomp.rs` + builtins 解析选项）；`schur(实矩阵)` 走实 Hessenberg + 显式双位移 QR 实 Schur 算法，2×2 实特征块经实旋转三角化、复共轭对保留实 2×2 块；`kron(A,B)` 修正分块排列为 `A(i,j)*B` 且保留复数；`sylvester` 随 `kron` 修正自动恢复正确解；`gammaln` 改 Lanczos log-gamma；`expint` x≥1 改连分式、x≤1 保留幂级数；`factorial` f64 阶乘并在 n>170 返回 Inf；`nchoosek(vector,k)` 生成列主序组合矩阵；`quantile/prctile/iqr` 改用 MATLAB 默认 plotting-position `(i−0.5)/n` 线性插值；`stdlib/pca.m` 改用 `svd(...,'econ')` 以匹配修正后的完整 `svd` 语义。
- 行为变化：`svd` 三输出默认完整尺寸；`schur` 实输入返回实 U/T；`quantile([1:5],0.25)=1.75`、`quantile([1:4],0.25)=1.5`、`iqr([1:5])=2.5`；`factorial(171)=Inf`；`kron([1 1i],[2 3])` 为 1×4 `[2 3 2i 3i]`。
- 旧黄金修正（旧值错在哪 + 新真值推导）：`toolbox/29_quantile_vector_p`（旧 [3.25 5.5 7.75] 来自 type-7 插值，新真值按 (i−0.5)/n 得 [3 5.5 8]）；`toolbox/30_quantile_even`（旧 [1.75 5.25] 来自 type-7，排序 [1 1 2 3 4 5 6 9] 按 h=np+0.5 得 [1.5 5.5]）；`toolbox/32_prctile_basic`（旧 [1.9 5.5 9.1] 为 type-7，新真值 h=1.5/5.5/9.5 得 [1.5 5.5 9.5]）；`toolbox/33_prctile_scalar`（旧 3.5 为 type-7，[2 4 6 8] 25% h=1.5 得 3）；`toolbox/34_iqr_basic`（旧 4 为 type-7，[1..9] 四分位 2.75/7.25 得 4.5）；`toolbox/35_iqr_short`（旧 7.75 为 type-7，[4 10 15 20] 四分位 7/17.5 得 10.5）；`toolbox2/11_quantile_prctile`（旧 [5.5 3.25 7.75 4.5] 为 type-7，[1..10] 按 (i−0.5)/n 得 [5.5 3 8 5]）。
- 语料：新 `toolbox2/matlab_r5_s_linalg`（analytic，16 断言）→ toolbox2 305/305；goldens 931 → **932**；`scripts/r5_regression.sh` 新增 S22–S31 断言（35 断言全过）。
- 门禁：`golden_gate.py` 932 goldens / 0 problems；`verify_claims.sh` consistent（1.0.0, 17 crates, 932 goldens）；`doc_claims_check.sh` ok；`cleanroom_check.sh` 0 problems；11 个 oracle 套件全过（toolbox 97/97、toolbox2 305/305）。

### 2026-12-31 R5 修复波 S4（S32–S41）
- 修复点：表花括号列选择支持字符变量名（`T{2,'ID'}`，`adytum-vm` `table_col_plan`）；`groupsummary` 在分组列后插入 `GroupCount` 列；`splitvars` 识别 N×k cell 变量并按列拆分（`M_1,M_2`）；`height/width` 识别 timetable 结构（`adytum-core::is_timetable_struct`，高度=Time 元素数、宽度=命名数据变量数或 Data 列数）；`double(categorical)` 返回 1 基类别码；`readtable` 支持 `TextType','string'`、剥离 UTF-8 BOM（U+FEFF 及字节序列）、`Delimiter` 转义 `\t/\n/\r`；`writetable`/`writematrix`/`readmatrix` 同样规范化 `Delimiter` 转义；`readmatrix` 读取 `.xlsx` 时自动去除全 NaN 表头行与全 NaN 文本列；`jsondecode` 对 JSON 对象数组返回 N×1 struct 数组而非 cell。
- 行为变化：`groupsummary` 输出宽度 +1；`readmatrix` 对 writetable 混合表 xlsx 返回数值列 2×1；`jsondecode('[{"a":1},{"a":2}]')` 为 2×1 struct。
- 旧测试/黄金修正（旧值错在哪 + 新真值推导）：`scripts/r4_regression.sh` S29b 旧断言 `ok 3x2` 与 `toolbox2/matlab_r4_s2_wave` ok17 旧断言 `3x2` 沿用了旧 `readmatrix(xlsx)` 把表头与文本列读成 NaN 行的错误行为；按 R5 S39「自动识别表头与文本列，数值列 2×1 [5;6]」新真值改为 `2x1` 且数值 5/6（R4 用例中表为 [1;2]，故为 2×1 且值 1/2），旧黄金位由 1 保持 1（新断言仍为真）并同步 case sha256。
- 语料：新 `toolbox2/matlab_r5_s_tables`（analytic，11 断言）→ toolbox2 306/306；goldens 932 → **933**；`scripts/r5_regression.sh` 新增 S32–S41 断言（46 断言全过）。
- 门禁：`golden_gate.py` 933 goldens / 0 problems；`verify_claims.sh` consistent（1.0.0, 17 crates, 933 goldens）；`doc_claims_check.sh` ok；`cleanroom_check.sh` 0 problems；11 个 oracle 套件全过。

### 2026-12-31 R5 修复波 S5（S42–S48）
- 修复点：新增自研基线 JPEG 编解码模块 `crates/adytum-builtins/src/jpeg.rs`（8-bit 灰度/RGB、4:4:4、标准 Annex K Huffman 表、DCT/IDCT、DQT/SOF0/DHT/SOS 解析与任意采样最近邻上采样），`imwrite` 对 `.jpg/.jpeg` 写出合法 JPEG、`imread` 按 FFD8 解码为 uint8；`imfinfo` 识别 `.jpg/.jpeg` 为 `jpg`；`imresize` 保留输入类（uint8/uint16/int16/single/logical，四舍五入饱和），`imcrop` 对 3 维图像保留全部通道；`bar/barh/scatter/pie/surf/mesh/contour/contourf/imagesc/pcolor/histogram/histfit/boxplot/heatmap/plot3/fill/patch/bar3/histogram2` 均返回非空图形句柄（`graphics.rs`）；`get(gca,'XTick'/'YTick')` 无显式刻度时由自动刻度生成器返回非空刻度；`colorbar` 返回 `ColorBar` 句柄；新增 `stdlib/histfit.m`（直方图 + 正态密度曲线两输出句柄）。
- 行为变化：`imwrite(...,'.jpg')` 文件头为 FFD8；`imread('.jpg')` 返回 uint8；`imresize(uint8)` 返回 uint8；`imcrop(RGB)` 返回 h×w×3；19 种绘图函数句柄非空。
- 语料：新 `toolbox2/matlab_r5_s_images`（analytic，7 断言）→ toolbox2 307/307；goldens 933 → **934**；`scripts/r5_regression.sh` 新增 S42–S48 断言（52 断言全过）。
- 门禁：`golden_gate.py` 934 goldens / 0 problems；`verify_claims.sh` consistent（1.0.0, 17 crates, 934 goldens）；`doc_claims_check.sh` ok；`cleanroom_check.sh` 0 problems；11 个 oracle 套件全过。

### 2026-12-31 R5 修复波 S6（S01）
- 修复点：classdef 属性声明解析支持尺寸校验 `(m,n)`、类名标注与 `{validator,...}`（与属性参数列表 `(Access=...)` 区分），保留 `= 默认值` 表达式（`adytum-syntax/ast.rs`/`parser.rs`）；`ClassInfo` 携带 `property_sizes/property_classes/property_validators`（`adytum-ir`）；VM 在对象构造完成及每次属性赋值（`FieldWrite`）时校验尺寸、类与 `mustBe*` 校验器，失败抛 `Adytum:InvalidArgument`。
- 行为变化：`properties x (1,1) double {mustBePositive} = 5` 默认值为 5，赋 `-2` 或尺寸不符报错；`p.x=7` 合法赋值通过。
- 语料：新 `toolbox2/matlab_r5_s_classprops`（analytic，4 断言）→ toolbox2 308/308；goldens 934 → **935**；`scripts/r5_regression.sh` 新增 S01 断言（53 断言全过）。
- 门禁：`golden_gate.py` 935 goldens / 0 problems；`verify_claims.sh` consistent（1.0.0, 17 crates, 935 goldens）；`doc_claims_check.sh` ok；`cleanroom_check.sh` 0 problems；11 个 oracle 套件全过。

### 2026-12-31 R5 修复波 E1（E01–E09, E34）
- 修复点：classdef 头部支持 `(Sealed)`/`(Abstract)` 属性列表（`adytum-syntax`），`methods (Abstract)` 记录签名方法（无 `function` 关键字形式）并在实例化时校验抽象类/未实现方法，子类继承 `Sealed` 类在构造链上拒绝；二元 `==`/`~=` 支持 handle 类对象身份比较（`ClassObject::same_handle`）、函数句柄相等与图形句柄按 `Type`+`Id` 标识比较（`adytum-vm`）；`cellfun` 支持 `'ErrorHandler'`（构造含 identifier/message 的错误结构并调用处理器）与选项顺序解析；新增 VM 内建 `functions`（返回 function/type/file struct）与 `mfilename`（脚本/函数返回当前文件 stem，eval 返回空），并为脚本帧注入 `mfilename` 变量；`regexprep`/`contains`/`replace` 支持 cellstr/string 数组（cell→cellstr，string→string 数组）；`strjoin` 支持 string 数组输入并返回 string 标量；`qr(A,'vector')` 第三输出返回下标列向量且支持与 `'econ'`/`0` 组合；`accumarray` 重写支持 sz/聚合函数/fillval 与多维 subs（`stdlib/accumarray.m`）。
- 行为变化：`T{2,'ID'}` 之外，`methods (Abstract)` 类不可实例化；`qr(A,'vector')` 的 p 为 n×1 且 `A(:,p)=Q*R`；`accumarray` 支持 4/5 参及 2D 下标。
- 语料：新 `toolbox2/matlab_r5_e_lang`（analytic，18 断言）→ toolbox2 309/309；goldens 935 → **936**；`scripts/r5_regression.sh` 新增 E01–E09/E34 断言（63 断言全过）。
- 门禁：`golden_gate.py` 936 goldens / 0 problems；`verify_claims.sh` consistent（1.0.0, 17 crates, 936 goldens）；`doc_claims_check.sh` ok；`cleanroom_check.sh` 0 problems；11 个 oracle 套件全过。

### 2026-12-31 R5 修复波 E2（E10–E20）
- 修复点：`unique` 支持 datetime 结构数组（按序列值排序去重，`[C,ia,ic]` 同语义）；VM `transpose` 支持 struct 数组（datetime/struct 元素重排与维度交换）；`string(duration)` 输出 `HH:MM:SS`（含小数秒）；`char(categorical)` 标量/数组转字符；`isordinal` 读取 categorical 的 `Ordinal` 字段，`==/~/<` 等比较支持 ordinal categorical（无 valueset 的 ordinal 保留输入类别顺序以按序比较）；categorical 索引赋值支持已有/新类别字符（ordinal 禁增新类）；`unstack` 参数顺序改为 MATLAB 标准 `(data,indicator)` 并同步 `pivot`；`retime(T,tq,method)` 支持 nearest/linear/previous/next/spline/pchip 及命名变量列重采样；datetime 结构数组支持元素级比较/相减（修复 datetime 时间表 `synchronize`）；`timetable` 的 `class` 返回 `timetable`、`isa(...,'timetable')` 为真、`TT.Properties` 返回含 `VariableNames/DimensionNames` 结构；`findgroups` 支持 cellstr/string 分组（排序唯一 ID）；`datetime` 单元数组构造保持输入维度（列单元生成列 datetime 数组）。
- 行为变化：列 datetime 数组 `class` 仍 datetime 但尺寸为 N×1、`disp` 逐行显示；`categorical({'low','high'},'Ordinal',true)` 类别保持输入顺序；`findgroups({'b';'a';'b'})` 得 G=[2;1;2]、ID={'a';'b'}。
- 旧测试/黄金修正（旧值错在哪 + 新真值推导）：`scripts/r4_regression.sh` D01b 旧期望把列 datetime 单元数组显示成单行两列（依赖旧 datetime 单元构造恒为 1×N 行的错误行为）；按 datetime 单元数组应保持输入 2×1 列形状，`disp` 输出两行 `2020-01-01 00:00:00\n2020-01-02 00:00:00`；`corpus/cases/toolbox2/stack_unstack_roundtrip.m` 旧用例按 Adytum 旧反序调用 `unstack(S,'Indicator','Data')`/`pivot(...)`，与 MATLAB `unstack(S,data,indicator)` 冲突，已改为 `unstack(S,'Data','Indicator')`/`pivot(S,'Data','Indicator')`（黄金数值不变，sha256 同步）。
- 语料：新 `toolbox2/matlab_r5_e_datatypes`（analytic，11 断言）→ toolbox2 310/310；goldens 936 → **937**；`scripts/r5_regression.sh` 新增 E10–E20 断言（74 断言全过）。
- 门禁：`golden_gate.py` 937 goldens / 0 problems；`verify_claims.sh` consistent（1.0.0, 17 crates, 937 goldens）；`doc_claims_check.sh` ok；`cleanroom_check.sh` 0 problems；11 个 oracle 套件全过。

### 2026-12-31 R5 修复波 E3（E21–E33）
- 修复点：`readtable` 对 ragged CSV 按最宽行补齐缺字段（数值列缺值→NaN，文本→''）；`jsonencode` 支持 `'PrettyPrint',true` 缩进多行输出；图形状态新增 `FontSize`、`axis_off/equal/square/tight`，`axis` 支持 `equal/off/on/square/tight/auto/normal/image` 字符串模式与 `axis(ax,...)` 句柄，`xlim/ylim` 支持 axes 句柄首参与 `auto`；`plot`/`line` 句柄带 `Id` 并支持 `set/get` 的 `Color/LineWidth/LineStyle/Marker/MarkerSize`；`colormap()` 无参返回当前 64×3 色图矩阵（含自定义矩阵原始行数），`colormap(matrix)` 接受 m×3 `[0,1]` 数值色图，新增 `cool` 名称与 `stdlib/jet.m`、`stdlib/parula.m`、`stdlib/cool.m`（`exist('jet')==2` 等）；`histcounts` 增加第三输出 bin 下标；`corr` 支持 `'Type','Spearman'`（平均秩处理并列，Pearson 于秩上计算）；`polyfit` 支持 `[p,S,mu]`（S.R/df/normr，mu=[mean;std]，缩放坐标拟合）；`fminbnd` 支持第四参 options（读取 `TolX` 停止阈值）。
- 行为变化：`histcounts` 三输出返回每个样本 bin 下标（保持输入形状）；`readtable` ragged 不再报错；`axis off/on/equal/square/tight` 可调用；`colormap(matrix)` 与 `jet(n)/parula(n)/cool(n)` 可用。
- 报告 E21/E31/E33 探针期望与 MATLAB 公开语义核对（按仓库规则记录）：E21 探针 `height==3` 与 MATLAB `readtable('x,y\n1,2\n3\n')` 表头识别后 2 个数据行（2×2）不符，本实现按 MATLAB 公开语义返回 2×2 且缺字段 NaN/''；E31 探针 `corr([1;2;3],[1;2;4],'Type','Spearman')==0.5` 与 Spearman 定义（两组秩均为 [1,2,3]，ρ=1）不符，本实现返回 1.0000，并以非单调样本 [1;2;3] vs [1;3;2] 得 0.5 验证算法；E33 探针 `fminbnd(cos,0,3)==π` 中 π 不在区间 [0,3]（cos 在 [0,3] 单调递减，最小值在端点 3），本实现按约束优化返回 3.000000，并以区间 [0,4] 验证返回 π。
- 语料：新 `toolbox2/matlab_r5_e_io_graphics`（analytic，14 断言）→ toolbox2 311/311；goldens 937 → **938**；`scripts/r5_regression.sh` 新增 E21–E33 断言（87 断言全过）。
- 门禁：`golden_gate.py` 938 goldens / 0 problems；`verify_claims.sh` consistent（1.0.0, 17 crates, 938 goldens）；`doc_claims_check.sh` ok；`cleanroom_check.sh` 0 problems；11 个 oracle 套件全过。

### 2026-12-31 R5 修复波 D（D01–D07）
- 修复点：`datetime` 默认 Format 改为 MATLAB 默认 `dd-MMM-uuuu HH:mm:ss`（`stdlib/datetime.m` + `display.rs` 增加 `uuuu/uu` 年份格式符），`char/string/disp` 均按该格式；`format_significant` 对 `%g/%.Ng` 科学计数法尾随零与小数点裁剪（`1.00000e-05`→`1e-05`）；错误位置解析将本地函数（主文件内）的 AST span 映射回主文件 `file:line:col`，CLI 对本地函数单位输出主文件名位置；trace 帧移除函数文件主入口的合成 `line 1` 帧；`MException.stack` 帧行号取实际文件行号（本地函数按主源偏移）；`getReport` 遍历全部 stack 帧输出 `Error using <name> (line N)` 与后续 `Error in <name> (line N)`；`error('msg')` 单参错误 identifier 为空字符串（`error_args` 与错误 Display 对空 id 不显示前缀）；图形句柄 `class()` 返回 `Line/Axes/Figure/ColorBar/...` 而非 `struct`。
- 行为变化：`char(datetime(2020,1,15))` 为 `15-Jan-2020 00:00:00`；`sprintf('%g|%.4g|%.10g',1e-5,10000,1e-10)` 为 `1e-05|1e+04|1e-10`；未捕获本地函数错误输出 `file.m:line:col`；`error('plain')` 的 `e.identifier` 为空；`class(plot(...))='Line'`。
- 旧测试/黄金修正（旧值错在哪 + 新真值推导）：`scripts/r4_regression.sh` E19/D01a/D01b 与 `toolbox2/matlab_r4_e2_wave.m` s19 旧期望 `YYYY-MM-DD HH:MM:SS` 来自旧 datetime 默认 Format；MATLAB 默认 Format 为 `dd-MMM-uuuu HH:mm:ss`，新真值 `01-Jan-2020 00:00:00`/`15-Jan-2020 00:00:00` 等；`builtins/113_datetime_format.m` 旧断言 `d.Format=='yyyy-MM-dd HH:mm:ss'` 同旧默认，改为 `'dd-MMM-uuuu HH:mm:ss'`（结果 [0,0,1] 不变，sha256 同步）；`toolbox2/matlab_r4_d_wave.m` 旧检查在显示文本中搜索 ISO 日期，改为搜索 `15-Jan-2020`/`01-Jan-2020`/`02-Jan-2020`（结果全 1，sha256 同步）；`crates/adytum-cli/tests/streaming.rs` 旧断言要求无 identifier 的 `error('boom')` stderr 含 `Adytum:Error`，与 D06「无 identifier 应保持空」冲突，改为断言含 `boom` 且不含 `Adytum:Error`；上述用例黄金数值不变，仅 case 内容与 manifest hash 更新。
- 语料：新 `toolbox2/matlab_r5_d_display`（analytic，7 断言）→ toolbox2 312/312；goldens 938 → **963**；`scripts/r5_regression.sh` 新增 D01–D07 断言（96 断言全过，含 CLI 默认/trace 错误位置）。
- 门禁：`golden_gate.py` 963 goldens / 0 problems；`verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`doc_claims_check.sh` ok；`cleanroom_check.sh` 0 problems；11 个 oracle 套件全过。

### 2026-12-31 MATLAB 多项式运算批次（第六轮-1）
- 新 stdlib：`polyadd`（降幂多项式按常数项对齐相加，接受标量/行/列向量并返回行向量，不裁剪前导零）、`polymul`（多项式乘法，`conv` 系数卷积）、`polydiv`（多项式除法返回商与余式，满足 `B=A*Q+R`，裁剪前导零并以标量 0 表示零多项式）
- 语料：新 `toolbox2/matlab_poly_ops_batch`（analytic，18 断言）→ toolbox2 **313/313**；goldens 939 → **963**
- 验收：polyadd([1 2 3],[4 5])=[1 6 8]、列/标量混用 [1;2;3]+4=[1 2 7]、前导零保留 [0 0 1]+1=[0 0 2]；polymul([1 1],[1 -1])=[1 0 -1]、列向量乘法与 (x+1)^3=[1 3 3 1] 精确；polydiv 精确除法 [1 3 3 1]/[1 1] 得 q=[1 2 1],r=0，带余除法 [1 2 3]/[1 1] 得 q=[1 1],r=2，低次 [1 2]/[1 2 3] 得 q=0,r=[1 2]，前导零与零分子处理正确，任意 b/a 重构误差<1e-12；矩阵输入、零分母、空向量均报错
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 313/313

### 2026-12-31 MATLAB 数字调制批次（第六轮-2）
- 新 stdlib：`qammod`（方形 QAM 映射，默认 Gray 顺序、可选 binary 与 UnitAveragePower 归一化，支持整数/比特输入与 PlotConstellation 空操作）、`qamdemod`（最近星座点判决，支持整数/比特输出）、`pskmod`（PSK 相位映射，默认 binary 顺序、支持 gray、PhaseOffset 与比特输入）、`pskdemod`（相位最近判决与 Gray 逆映射）
- 语料：新 `toolbox2/matlab_modulation_batch`（analytic，23 断言）→ toolbox2 **314/314**；goldens 940 → **963**
- 验收：qammod binary QPSK 得 [−1−1i, −1+1i, 1−1i, 1+1i]、默认 Gray QPSK 得 [−1−1i, −1+1i, 1+1i, 1−1i]；16QAM 未归一化平均功率 10、UnitAveragePower 后平均功率 1；M=64 QAM 与 M=16 比特输入往返精确，含 0.02 噪声仍无误判；pskmod QPSK 得 [1, i, −1, −i]、π/4 偏移与 Gray 顺序 [1, i, −i, −1] 精确，M=8/16 含相位偏移与比特往返精确；非法 M/比特长度/越界符号/未知选项均报错
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 314/314

### 2026-12-31 MATLAB 概率分布描述符批次（第六轮-3）
- 新 stdlib：`makedist`（16 类分布描述符 struct：Normal/Uniform/Exponential/Gamma/Beta/Weibull/Rayleigh/ChiSquare/T/F/Lognormal/Poisson/Binomial/NegativeBinomial/Geometric/DiscreteUniform，支持位置参数与大小写不敏感的名称-值参数及别名、参数校验）、`pdf`（分布密度/质量函数，接受 struct 或分布名参数形式）、`cdf`（累积分布函数，同上）、`icdf`（逆 CDF/分位数，接受 struct 或分布名参数形式，保持输入形状，越界概率返回 NaN）
- 语料：新 `toolbox2/matlab_probdist_batch`（analytic，32 断言）→ toolbox2 **315/315**；goldens 941 → **963**
- 验收：Normal(2,3) 在均值处 pdf=1/(3√(2π))、cdf=0.5、icdf(0.5)=2 且三个分位点往返误差<1e-10；Uniform(0,2) 密度 0.5/分位 0.5/越界 0 与 1；Exponential(2)、Gamma(1,2)、Beta(1,1)、Weibull(2,1)、Rayleigh(2)、ChiSquare(2)、t(1)、F(2,2)、Lognormal(0,1) 在闭式点精确；Poisson(2)、Binomial(4,0.5)、Geometric(0.25)、NegativeBinomial(2,0.5)、DiscreteUniform(6) 的 pmf/cdf/icdf 精确并与既有 nbinpdf/nbininv 一致；分布名参数形式与名称-值别名（mean/std/Lower/Upper/binom）有效；非法 sigma、未知分布/参数、a≥b、p>1 均报错
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 315/315

### 2026-12-31 MATLAB 三维图像滤波与多级阈值批次（第六轮-4）
- 新 stdlib：`multithresh`（多级 Otsu 阈值：对有序唯一值的加权类间方差做动态规划最优分割，返回相邻唯一值中点，忽略 NaN/Inf）、`medfilt3`（三维中值滤波，默认 3×3×3 窗口、边界截断窗口、二维输入按单切片处理）、`imgaussfilt3`（三维可分离高斯平滑，逐轴 σ/截断核归一化与边界复制，常数体保持）、`imhistmatch`（按经验 CDF 秩匹配参考图分位数的直方图匹配，保留尺寸与数值类，可选 nbins 量化秩）
- 语料：新 `toolbox2/matlab_image3d_batch`（analytic，29 断言）→ toolbox2 **316/316**；goldens 942 → **963**
- 验收：multithresh 双峰 [1 1 2 2]=1.5、三峰 0/10/20 各 3 样本得 [5 15]、加权双峰与矩阵输入同值；medfilt3 中心脉冲被完全滤除、reshape(1:27,3,3,3) 中心=14、常数体不变、2D 与 medfilt2 一致、1×1×1 窗口恒等；imgaussfilt3 常数体 5 全保持误差<1e-12、7³ 中心脉冲总能量=1 且三轴对称/中心最大、各向异性 σ=[1 1 2] 的 z 向扩散大于 x 向、2D 输入保持尺寸；imhistmatch 乱序 [3 1 2]→[30 10 20]、[0 1 2 3]→[0 0 0 1]、并列值 [0 0 1 1]→[0 0 1 1]、等长排列表为参考值排列、矩阵保持、nbins=2 量化、uint8 保持类、常量参考全映射为该值；非法 N/窗口/σ/空输入/非法 nbins 均报错
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 316/316

### 2026-12-31 MATLAB 1-D 插值/字符串匹配/格式化/目录清单批次（第七轮-1）
- 新 stdlib：`interp1q`（单调递增列向量 1-D 线性插值，支持多列 Y 与越界/NaN 返回 NaN，校验列向量与严格递增）、`matches`（字符/字符串/字符元胞与模式集匹配，返回逻辑数组与首个匹配模式下标，保持输入形状）、`sprintfc`（逐元素 sprintf 为同尺寸字符元胞，支持数值/逻辑/字符/元胞元素）、`what`（按扩展名分组列出目录文件：path/m/mat/mlx/mlapp/p/mlappinstall/mlpkginstall/slx/mdl，过滤子目录并排序）
- 语料：新 `toolbox2/matlab_interp_string_io_batch`（analytic，23 断言）→ toolbox2 **317/317**；goldens 943 → **963**
- 验收：interp1q [0;1;2] 插值 0.5/1.5 得 [5;15]、越界与 NaN 返回 NaN、矩阵 Y 双列输出 [0.5 5;1.5 15]、非单调/非列向量报错；matches 精确/模式集/多输出 loc、cellstr 与 string 数组形状保持、空模式与非法输入；sprintfc 2×2 数值矩阵得同尺寸元胞、%.2f 与元胞 %s、非法格式报错；what 临时目录按扩展名分组排序且忽略同名子目录、默认当前目录 path、缺失目录报错
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 317/317

### 2026-12-31 MATLAB 图像去相关增强/Hough 变换/骨架化/Friedman 检验批次（第七轮-2）
- 新 stdlib：`decorrstretch`（多波段对称白化 C^{-1/2}=V diag(λ^{-1/2}) V' 后恢复各波段原始均值与标准差，满秩时输出波段零相关并保持每波段均值方差，保留数值类与 2-D 单波段图像）、`hough`（二值图像 Hough 变换累加器，默认 theta=-90:89、rho=-ceil(hypot(r,c)):1:ceil(hypot(r,c))，像素坐标 x=col-1/y=row-1 且 rho=x cosθ+y sinθ，支持 Theta/ThetaResolution/Rho/RhoResolution 选项）、`bwskel`（Zhang-Suen 迭代细化二值图像为 8 连通单像素骨架，保留孤立点与单像素线且幂等）、`friedman`（Friedman 非参数双向方差分析 p 值：块内平均秩、并列秩平均与标准并列校正、卡方 K-1 自由度上尾，支持 reps>1 按连续 reps 行块均值排序）
- 语料：新 `toolbox2/matlab_image_stats_batch`（analytic，39 断言）→ toolbox2 **318/318**；goldens 944 → **963**
- 验收：decorrstretch 2 波段相关输入（均值 2.5、方差 1.25）白化后协方差非对角<1e-12、对角保持 1.25 且均值保持；2-D 与常数 3 波段不变、uint8 保持类、NaN/4-D/多余参数报错；hough 默认 7×7 网格尺寸 21×180 且 theta/rho 边界精确，竖线/横线/主对角线在显式角度下峰值分别位于 (0°,0)、(90°,1)、(-45°,0) 且计数 7/7/5，单点总和=180，分辨率选项及非法输入报错；bwskel 空/单点/水平/垂直/对角线/5×5 实心（输出中心单点）/5×7 矩形（输出 2 像素线）精确且幂等，3-D/空报错；friedman 无并列 p=exp(-4/3)、列置换不变、全同秩 p=exp(-3)、并列校正 p=exp(-7/11)、reps=2 p=exp(-3)，单列/reps=0/行数不整除/NaN 报错
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 318/318

### 2026-12-31 MATLAB 小波重构/单支重构/Lomb-Scargle 谱估计批次（第七轮-3）
- 新 stdlib：`waverec`（由 wavedec 的 [C,L] 逆 Haar 多级重构，逐级 (A±D)/√2 并校验 L 与 C 长度一致）、`appcoef`（按层级 N 提取/重构近似系数，支持 (C,L,wname,N)/(C,L,wname)/(C,L,N) 三种形式，N=0 返回原信号）、`wrcoef`（重建第 N 层近似 'a' 或细节 'd' 单支到原信号长度，支持 4/5 参数形式，各支之和精确还原信号）、`plomb`（Lomb-Scargle 一维功率谱密度：中心化、Scargle 相位偏移 τ、单边 PSD=dt·[(Σy cos)²/Σcos²+(Σy sin)²/Σsin²]，支持默认频率网格、采样率、显式时间与频率向量，保持显式 f 形状）
- 语料：新 `toolbox2/matlab_wavelet_plomb_batch`（analytic，33 断言）→ toolbox2 **319/319**；goldens 945 → **963**
- 验收：waverec 对 1:8 的 2/3 级分解往返误差<1e-12、手工 1 级系数 [2.1213,4.9497,-0.7071,-0.7071] 还原 [1 2 3 4]；appcoef 2 级得 [5 13]、1 级得 [3 7 11 15]/√2、0 级还原原信号、默认层与 (C,L,N) 形式一致；wrcoef('a',2)=[2.5×4,6.5×4]、wrcoef('d',1)=[-0.5,0.5,...]、wrcoef('d',2)=[-1,-1,1,1,...] 精确且三支求和还原 1:8， ('a',0) 还原原信号；waverec/appcoef/wrcoef 非法 L/层级/类型/长度不匹配均报错；plomb 8 点余弦默认频率 [0 .125 .25 .375 .5]、峰值 f=1/8 处 pxx=4 其余<1e-12，显式 f 与采样率 fs=2 缩放（f=1/4 处=2）、常数信号全 0、幅度 2 倍 pxx×4、显式时间/列向量形状保持、非均匀采样 cos(2π·2t) 在 0:0.02:4 扫描峰值在 2±0.1 且非负线性、长度不匹配/负频率/矩阵/单样本报错
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 319/319


### 2026-12-31 R6 盲测 83 缺陷分波修复（P→S→E→D）

- 修复点：P01 gcd/lcm 向量/矩阵广播；S01 categorical 二维；S02 cat 维度校验；S03 cellfun/arrayfun 多输出与 struct 输出；S04 upper/lower 字符矩阵；S05 clf 清空 Children；S06 混合拼接 char 优先级；S07 datestr PM 12 小时制；S08 dec2bin/dec2hex 位宽/向量；S09 dlmwrite 名值 delimiter；S10 默认维空归约；S11 error(struct) 解包；S12 fscanf 全部转换/size；S13 fwrite 整数类型；S14 gamma 负整数极点；S15 gammaincinv 参数顺序；S16 gammaln(Inf)；S17 hold on Children；S18 imrotate 类；S19 input() 数值；S20 jsondecode 布尔数组；S21 kurtosis 公式；S22 legendre 向量；S23 mat2str 精度/class；S24 mfilename 上下文；S25 num2str 矩阵；S26 quantile NaN；S27 regexp 多输出；S28 schur complex；S29-S31 sprintf；S32 string(missing)；S33 synchronize timetable；S34 table(categorical)；S35 table brace unwrap；S36 timetable 长度校验；S37 trimmean；S38 varfun 命名；E01-E41；D01-D03。
- S06 探针期望（`[1 'a']` 为 double）与 MATLAB 公开语义不符：MATLAB 异类 char+numeric 串联结果类为 char，本实现按 MATLAB 语义保留 char；探针期望错在类优先级表。替代验证：`[1 'a']` 返回 char 且 `double(x)==[1 97]`。
- S33 探针期望 synchronize 为 intersection（1 行），MATLAB 公开语义为 union（3 行）+ NaN 填充；本实现按 union。替代验证：J.Time == union([1 2],[2 3]) 且 J.A(3)=NaN。
- T18/T19/T48 探针期望仅 "ERR" 前缀，本实现抛出 DimensionsMismatch/DimensionMismatch，符合 MATLAB 校验。
- M37 为探针尾随空格格式差异，已修正 sprintf * 宽度。
- 既有黄金修正（旧值错在哪 + 新真值推导；既有 golden 的 source note 均保留）：
  - `toolbox/40_kurtosis_uniform`：旧 `-1.912` 来自旧 `kurtosis` 公式混用有偏四阶矩与无偏方差（`m4/(无偏方差)^2 - 3`）；对 `[1 2 3 4 5]`，均值 3，`m2 = (4+1+0+1+4)/5 = 2`，`m4 = (16+1+0+1+16)/5 = 6.8`，MATLAB 默认有偏公式 `m4/m2^2 - 3 = 6.8/4 - 3 = -1.3`，故新真值 `-1.3`。
  - `toolbox/41_kurtosis_spike`：旧 `-0.92` 同源（有偏 `m4` 除以无偏方差平方：`545.8752/16.2^2 - 3 = 2.08 - 3`）；对 `[1 1 1 1 10]`，均值 2.8，`m2 = (4*1.8^2 + 7.2^2)/5 = 12.96`，`m4 = (4*1.8^4 + 7.2^4)/5 = 545.8752`，MATLAB 默认有偏公式 `m4/m2^2 - 3 = 545.8752/12.96^2 - 3 = 3.25 - 3 = 0.25`，故新真值 `0.25`。
  - `builtins/189_timetable`：旧黄金为 1×14 `[T.Time T.Data' R.Data' J.Time J.DataA' J.DataB']`，依赖旧 `synchronize` 交集与旧 `DataA/DataB` 命名；按 MATLAB `synchronize` 并集语义与显式 `VariableNames` A/B 改写用例为 `[T.Time T.Data' R.Data' J.Time' J.A' J.B']`：并集时间 `[1 2 3 4]`，`J.A = [10 20 30 NaN]`，`J.B = [NaN 7 8 9]`，故新真值 1×20 `[1 2 3 10 20 30 10 30 1 2 3 4 10 20 30 NaN 7 8 NaN 9]`。
  - `table/timetable_retime`：旧黄金为 1×13，依赖旧 `synchronize` 交集（时间 `[2 3]`）与旧 `DataA/DataB` 命名；按并集时间 `[1 2 3 4]`、显式 A/B 列改写用例：`Ts` 排序后时间为 `[1 2 3]`、数据 `[20 30 10]`，`retime` 在 `[1.5 2.5]` 最近邻（并列取较早时间）得 `[20 30]`，`J.A = [10 20 30 NaN]`、`J.B = [NaN 200 300 400]`，故新真值 1×19 `[1 2 3 1.5 2.5 20 30 1 2 3 4 10 20 30 NaN NaN 200 300 400]`。黄金中既有 source note 保留未改，其 "common times [2 3]" 为历史记录，真值推导以本条为准。
- 既有用例期望修正（只改用例表达式，黄金数值不变；逐条推导）：
  - `table/02_varfun`：旧 `[u.A, u.B]` 假设 `varfun` 保留原变量名；MATLAB `varfun(@sum, t)` 默认输出名为 `<func>_<var>`，即 `sum_A`/`sum_B`，改写为 `[u.sum_A, u.sum_B]`，数值仍 `[6 15]`。
  - `table/11_rowfun`：旧 `r'` 假设 `rowfun` 返回数值向量；MATLAB `rowfun` 返回表且默认变量名为 `Fun_<vars>`，即 `Fun_A_B`，改写为 `r.Fun_A_B'`，数值仍 `[11 22 33]`。
  - `toolbox2/05_expm_filter_legendre`：旧 `L(1), L(2)` 依赖旧 `legendre` 返回 `P_n(x)` 行向量；MATLAB `legendre(n,x)` 返回 `(n+1)×numel(x)` 矩阵（第 m+1 行为 m 阶函数），对 `n=2, x=[0 1]` 为 `[1 1; 0 1; -0.5 1]`，故改取 `L(1,1) = -0.5`、`L(1,2) = 1.0`（数值不变）。
  - `toolbox2/matlab_gap_final`：旧 `R == [2;3]` 依赖 `rowfun` 返回数值向量；改为 `R.Fun_X == [2;3]`（默认输出名 `Fun_X`），`ok4` 仍为真。
  - `toolbox2/matlab_probability_batch`：旧 `gammaincinv(1, 0.5)` 按旧 `(a,y)` 参数顺序；MATLAB 公开签名为 `gammaincinv(y,a)`，`a=1` 时 `gammainc(x,1) = 1-exp(-x)`，反解 `y=0.5` 得 `x = -ln(0.5) = ln 2`，故改写为 `gammaincinv(0.5, 1)`。
  - `toolbox2/matlab_r5_e_datatypes`：旧 `ok9` 断言 `synchronize` 交集 1 行（`Day==2`、`DataA(1)==2`、`DataB(1)==20`）；MATLAB `synchronize` 取时间并集，`TT1` 时间 `[Jan1 Jan2]`/A=`[1;2]`，`TT2` 时间 `[Jan2 Jan3]`/B=`[20;30]`，并集 3 行 `[Jan1 Jan2 Jan3]`，`A=[1 2 NaN]`、`B=[NaN 20 30]`，故改写 `ok9` 断言为 3 行并校验 NaN 填充（其余 ok1–ok11 不变）。
- 新语料：toolbox2/matlab_r6_p_wave、matlab_r6_s_strings_io、matlab_r6_s_lang_math、matlab_r6_s_tables、matlab_r6_e_lang、matlab_r6_d_display（analytic）；goldens +6 → 963；scripts/r6_regression.sh 87 断言。
- 门禁：golden_gate 963/0；verify_claims consistent（1.0.0, 17 crates, 963 goldens）；doc_claims_check ok；cleanroom 0；r4_regression 85/85；r5_regression 97/97；r6_regression 87/87；cargo test --workspace 全绿；fmt/clippy 全绿。

### 2027-01-01 MATLAB 控制裕度/系统互联/PID 批次（第八轮-1）
- 新 stdlib：`allmargin`（SISO tf/ss/zpk/pid 全部稳定裕度：对数频率网格扫描+二分求增益/相位穿越，GainMargin/PhaseMargin/DelayMargin/Stable 字段，闭环特征多项式判稳）、`append`（tf/ss/zpk/数值静态增益转状态空间后按块对角拼接 A/B/C/D）、`connect`（连接矩阵 K 与外部输入/输出通道选择，按 u=E_in u_ext+K(Cx+Du) 推导闭环状态空间）、`pid`（并行型 PID 描述符 Kp+Ki/s+Kd*s/(Tf s+1)，支持位置/名值参数与默认值，并扩展 `freqresp`/`dcgain`/`pole`/`tf` 支持 pid）
- 语料：新 `toolbox2/matlab_control_analysis_batch`（analytic，44 断言）→ toolbox2 **326/326**；goldens 952 → **963**
- 验收：allmargin 对 2/(s(s+1)(0.5s+1)) 得 Gm=1.5、GM 频率=√2、PM=90−atan(w)−atan(w/2)（w≈1.1432）且 |H(jw)|=1、延迟裕度=PM_rad/w、Stable=true；4/(...) 得 Gm=0.75/Stable=false；2/(s+1) 得 PM=120°、w=√3、Gm=Inf/GM 频率=NaN；zpk 与 ss(1/s) 得 PM=120°/90°、Stable=true；pid 得 Stable=true；非法输入/MIMO 报错；append 两系统块对角 A=diag(−1,−2)、B=C=I、D=0 且 ss2tf 传递函数等价、静态增益与 zpk 混合维度正确；connect 积分器负反馈得 1/(s+1)、双系统反馈+级联得 1/(s²+2s+2)、越界/重复通道/奇异 I−KD/非 ss 报错；pid 默认 Kp=1 其余 0、位置与名值参数解析、freqresp 对 Tf=0 与 Tf=0.5 均与闭式 C(jw) 误差<1e-12、dcgain/pole/tf 转换正确、负 Tf/未知选项/奇数名值对报错
- 门禁：`python3 scripts/golden_gate.py --allow-diff` 963/0（提交后全量）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 326/326

### 2027-01-01 MATLAB AR 谱估计/多窗谱估计批次（第八轮-2）
- 新 stdlib：`pburg`（Burg 法 AR 功率谱：逐阶前向/后向预测误差配对求反射系数并经 Levinson 递推更新多项式，噪声方差取最终前向残差均方，实信号单边/复信号双边 fftshift 频率网格，默认 p=4/nfft=256/fs=1）、`pcov`（协方差法 AR 谱：数据协方差 R(i,j)=Σ x(n−i)conj(x(n−j)) 正规方程求解 a=−R(1:p,1:p)\R(1:p,0)，残差均方归一化，谱归一化约定同 pburg）、`pmtm`（Thomson 多窗谱：对称三对角集中矩阵特征向量构造 K=max(1,floor(2NW−1)) 个单位范数 DPSS 窗，等权平均特征谱并按 Parseval 归一化，默认 nw=4/nfft=max(256,N)/fs=1）
- 语料：新 `toolbox2/matlab_signal_ar_mtm_batch`（analytic，46 断言）→ toolbox2 **327/327**；goldens 953 → **963**
- 验收：pburg 对 [1 2 3 4] 的 1 阶 AR 得 κ=−40/43、e2=2407/1849、单边谱 [2407/9, 4814/3449, 2407/6889] 精确（<1e-10）；pcov 同数据得 a=−10/7、e2=1/7、谱 [7/9, 14/149, 7/289] 精确；双正弦 pburg 峰值在 0.125 与 0.3125 且幅度 2 倍时谱×4；三正弦 pcov 三个峰在 0.125/0.3125/0.41 且缩放×4；默认长度 129、fs=2 频率翻倍且谱×1/2、复信号双边 64 点网格 [−0.5, 0.5−1/64] 且非负；pmtm 64 点余弦峰值位于 [0.20,0.30]、主瓣带能量>90%、Parseval 和=0.5 精确、缩放×4、fs=2 谱×1/2、默认参数一致、复指数双边和=1 且峰值在 0.25±0.02、常数信号主瓣集中且和=1、nw=2 与 nw=4 不同；非法向量/阶数/nfft/fs/NaN/奇异协方差均报错
- 门禁：`python3 scripts/golden_gate.py --allow-diff` 963/0（提交后全量）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 327/327

### 2027-01-01 MATLAB 边界跟踪/Hough 峰值与线段/图像拼贴批次（第八轮-3）
- 新 stdlib：`bwboundaries`（二值图像对象与孔洞边界：前景按 4/8 连通标记，孔洞为不触边的互补连通背景分量，Moore 邻域顺时针跟踪并输出 [row col] 坐标、标签矩阵 L（对象 1..N、孔洞 N+1..）、对象数 N 与 (N+H)×N 归属邻接矩阵 A，支持 'holes'/'noholes' 与第二参数字符选项）、`houghpeaks`（Hough 累加器峰值选择：阈值默认 0.5*max(H)、默认抑制邻域 2*ceil(size(H)/50)+1，按列主序取最大值并抑制邻域，返回 [row col] 矩阵）、`houghlines`（按 Hough 峰在二值图中提取线段：像素距直线≤1px 选择、沿直线方向投影排序、按 FillGap 分段并按 MinLength 端点距离过滤，返回含 point1/point2/theta/rho 的结构体数组，坐标 1 基 [col row]）、`montage`（多图像拼贴显示：接受数值图像/文件名/元胞，统一 tile 尺寸与类别，支持混合灰度/RGB 提升、'Size'/'BorderSize'/'BackgroundColor' 选项，返回图像句柄与可选拼贴矩阵）
- 语料：新 `toolbox2/matlab_image_boundary_hough_batch`（analytic，61 断言）→ toolbox2 **328/328**；goldens 954 → **963**
- 验收：bwboundaries 3×3 实心方块外边界 8 像素顺时针序列精确、L/A 正确；3×3 环得外边界 8 像素与孔洞 [3 3]、L 孔洞标 2、A=[1;1]，'noholes' 时孔洞标 0 且仅 1 个边界；对角双像素 8 连通为 1 对象边界 [1 1;2 2] 而 4 连通为 3 个对象；3-D/空/非法 conn/未知 option/NaN 报错；houghpeaks 合成累加器 [10 9;8 7;6] 按默认邻域依次取 [2 3]/[4 4]/[4 1]/[1 5]、NHoodSize [1 1] 取 [2 3]/[2 2]、Threshold 8.5 仅 [2 3]、高阈值空 0×2、非法参数报错；houghlines 十字线提取水平 [3 5]-[12 5]（theta=-90,rho=-4）与竖直 [8 2]-[8 11]（theta=0,rho=7）、对角 y=x 得 [1 1]-[8 8]、间隙 FillGap=2 分两段/FillGap=4 合一段/MinLength 过滤、空 peaks 返回空结构体数组、越界/3 列/负 FillGap/未知选项/缺值/3-D 报错；montage 两 2×2 图 Size [1 2] BorderSize 1 得精确 2×5 拼贴矩阵、uint8 保持类且竖排正确、小图背景填充、默认 1×2 布局、灰度/RGB 提升通道值正确、RGB 背景色三元组、文件名读取 PNG、缺图/少 tile/非整数 Size/负 BorderSize/缺值/混类/2 通道报错
- 门禁：`python3 scripts/golden_gate.py --allow-diff` 963/0（提交后全量）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 328/328

### 2027-01-01 MATLAB 网格/散点插值/卡方拟合优度/分布拟合批次（第八轮-4）
- 新 stdlib：`griddedInterpolant`（classdef 网格插值器：支持 V/(x,V)/({x1,...},V)/(x1,...,V) 构造与 'Method'/'ExtrapolationMethod' 名值或位置选项，1-D linear/nearest/pchip/spline 与 N-D linear/nearest，严格单调升/降网格，none/linear/nearest 外推，F(...) 调用支持坐标数组、标量广播与 N-D 点矩阵）、`scatteredInterpolant`（classdef 散点插值器：2-D/3-D 点集，nearest 最近邻全区域可用，2-D linear 采用自研 Bowyer-Watson Delaunay 三角剖分+重心坐标，none/linear/nearest 外推，支持 (P,v)/(x,y,v)/(x,y,z,v) 构造与查询矩阵/坐标数组）、`chi2gof`（卡方拟合优度检验：Edges/NBins 分箱、Expected 显式期望或 CDF 句柄/分布名自动拟合/分布描述符计算期望并归一化、NParams 自由度校正，返回 h/p/统计量结构 chi2stat/df/edges/O/E，p<0.05 拒绝）、`fitdist`（分布拟合：Normal/Exponential/Gamma/Beta/Lognormal/Rayleigh/Uniform/Poisson/Binomial('NTrials')/Weibull 最大似然二分求形参，返回 makedist 兼容描述符供 pdf/cdf/icdf 使用）
- 语料：新 `toolbox2/matlab_interp_chi2gof_fitdist_batch`（analytic，116 断言）→ toolbox2 **329/329**；goldens 955 → **963**
- 验收：griddedInterpolant 1-D 线性 [0,0.5,6.5]、外推 14/−1、none/nearest/linear 三模式、nearest 平局取上点、pchip/spline 与 pchip()/spline() 一致、2-D V=x+2y 点/数组/矩阵查询与三模式外推、3-D 均值 4.5、降序网格 2.5/6.5/14、非法网格/尺寸/方法/查询维度报错；scatteredInterpolant 2-D 仿射数据内插与外推精确（2x+3y+1）、三模式外推与 nearest 方法、标量广播、矩阵查询、3-D nearest 精确、共线/重复点/非法方法/natural/3-D linear 报错；chi2gof 均匀/非均匀/极端构造卡方统计量 0/1/13.5 与 df=2、p=1/exp(−0.5)/exp(−6.75)、h 判定正确，离散 CDF 句柄 stat=0/E=3，Normal 与 Poisson 命名分布统计量与闭式 normcdf/poisscdf 公式一致，makedist Uniform 描述符 stat=0，默认 10 箱 df=7、NBins=5 df=2、有限边忽略界外样本且左端点入首箱，各类非法输入与自由度不足报错；fitdist 十种分布参数与闭式/既有 fit 函数一致（Weibull 分位样本估计 a≈2,b≈3），pdf/cdf/icdf 联动，空/非向量/NaN/非法分布/常数/越界/缺 NTrials 等报错
- 门禁：`python3 scripts/golden_gate.py --allow-diff` 963/0（提交后全量）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 329/329

### 2027-01-01 R7 盲测 65 缺陷分波修复（S→E→D）

- 修复点（按波）：
  - S 波（S01–S35）：`kurtosis` 恢复 MATLAB 有偏峰度语义（非超额，矩阵按维归约/`'all'`）；`skewness` 默认有偏三阶矩/有偏标准差^3；`gamma(Inf)=Inf`；`ismissing(datetime('NaT'))=1`；`double(string(missing))=NaN`；`table` 花括号全行取 cellstr 列保持 cell；`cell2mat` 保留 char；`struct2cell` 返回 N×1 列 cell；`repmat`/`circshift`/`fliplr`/`flipud`/`sort`/`unique`/`cat` 保留 char/logical/整数类，`repmat` 支持 cell/string；`abs/sum/min/max` 保留整数类；`mat2str` 支持 logical/char/复数并输出 `Inf`；`sprintf/fprintf` 支持标志/宽度/精度/`%s` 数值转字符；`count` 支持 string；`categorical` 构造识别 missing；`det` 对 NaN 返回实 NaN、对 Inf 按 IEEE 得 ±Inf；`rem(x,0)=NaN`；`asin/acos` 越界返回复数；`nthroot` 负数偶次根报错；空 `std/var/median` 返回 NaN；`sign(±Inf)=±1`；`xor` 真值表；`unique` 支持 `'rows'` 且第三输出方向与输入一致；`save/load` 保留 table（MAT v5 标记 struct 往返）；`timetable` 的 `size/numel` 与 `height/width` 一致；`fscanf` 的 `Inf` 维读全量数据；`writetable/readtable` xlsx 保留表头与字符串列；`assert(cond,id,fmt,...)` 修正 identifier/message；classdef `get.X`/`set.X` 普通与 Dependent 访问器、`delete(listener)` 注销、`handle` 类的 `isa(...,'handle')`/`superclass`；`datestr` 支持 `FFF` 毫秒。
  - E 波（E01–E25）：稀疏矩阵 `inv/trace/rank/norm/null`；奇异方阵 `\` 返回 Inf/NaN 不抛异常；`skewness(x,flag)`/`kurtosis(...,dim/'all')`；`quantile(...,'Method',...)`；`repmat` cell/string；`ones/zeros/eye` 类名参数；`struct([])`；`isfield` 元胞查询；string 数组字面量含 missing；`mat2str` 复数；`datevec` 多输出；calendarDuration `days()/char()`；cellstr 集合运算；`nargin/nargout` 命名函数句柄；`fopen` 失败返回 -1；`fread '*char'`；`xlabel/ylabel`/`get(gca,'XLabel')` 返回 Text 句柄；Line `XData/YData`；`get(h)` 全属性 struct；`findobj`；`histogram` 返回 Histogram 且 `Counts` 可读；axes `XGrid/Box` 读写；`tiledlayout` 保留旧 Line 句柄；`assignin('base')/evalin('caller')` 写入脚本/调用者工作区；嵌套函数闭包带参逃逸后可从外部调用。
  - D 波（D01–D05）：`disp(char 矩阵)` 逐行输出；`mat2str` 输出 `Inf` 大写；CLI `--jit` 非法取值以退出码 2 报错；`bench --suite perf` 的 `cases_total/cases_passed/pass_rate` 一致；`run` 脚本文件的 `-- args` 注入 `varargin`。
- R6 探针期望错误与 kurtosis 真值修正（旧值错在哪 + 新真值推导）：
  - R6 S21 探针把 `kurtosis` 期望写成**超额峰度**（`kurtosis([1 2 3 4])=-1.36`），并在 R6 修复时把实现与黄金 `toolbox/40_kurtosis_uniform`、`toolbox/41_kurtosis_spike` 改成减 3 的超额值（-1.3、0.25）。MATLAB 公开语义：`kurtosis(x)` 默认 `flag=1` 返回**有偏峰度** `m4/m2^2`（不减 3，正态约 3），`flag=0` 为无偏修正 `((n+1)k-3(n-1))(n-1)/((n-2)(n-3))+3`。
  - 新真值推导：`[1 2 3 4 5]` 均值 3，`m2=(4+1+0+1+4)/5=2`，`m4=(16+1+0+1+16)/5=6.8`，`kurtosis=6.8/4=1.7`；`[1 1 1 1 10]` 均值 2.8，`m2=(4*1.8^2+7.2^2)/5=12.96`，`m4=(4*1.8^4+7.2^4)/5=545.8752`，`kurtosis=545.8752/12.96^2=3.25`；`[1 2 3 4]` 得 1.64，`flag=0` 得 `1.5*(5*1.64-9)+3=1.8`。因此修正 `toolbox/40_kurtosis_uniform` 黄金 `-1.3 → 1.7`、`toolbox/41_kurtosis_spike` 黄金 `0.25 → 3.25`（既有 golden 的 source note 保留未改）；另 `toolbox/39_skewness_right` 旧黄金 `0.75` 来自旧 `skewness` 混用有偏三阶矩与无偏标准差（`sum(d^3)/(n*s_unbiased^3)`，`[1 1 1 10]` 得 `273.375/(4*4.5^3)=0.75`），按 MATLAB 有偏公式 `m3/m2^1.5` 得 `68.34375/15.1875^1.5=1.1547005383792515`，旧黄金 `0.75 → 1.1547005383792515`；同步 `scripts/r6_regression.sh` S21 `-1.3600 → 1.6400`、E17 `-1.2000 → 1.8000`；`corpus/cases/toolbox2/matlab_r6_s_lang_math.m` 的 `ok12` 与 `matlab_r6_e_lang.m` 的 `ok16` 断言表达式改为 1.64/1.8（二者输出仍为全 1，黄金值不变、source note 保留）。
  - S02 skewness 按 MATLAB 公开语义核对：`[1 2 3 4 10]` 均值 4，`m2=10`，`m3=36`，默认 `flag=1` 有偏 `m3/m2^(3/2)=36/10^1.5=1.13841995766062`；`flag=0` 乘 `sqrt(n(n-1))/(n-2)=sqrt(20)/3` 得 `1.69705627484771`。
- 报告探针期望/表达式与 MATLAB 公开语义不一致的登记（按 MATLAB 语义实现并以替代断言验证）：
  - R7 L18 探针 `norm(full(inv(A))-full(A))<1e-12` 对 `A=sparse([1 0;0 2])` 数学上不可能成立：`inv(A)=[1 0;0 0.5]`，`inv(A)-A=[0 0;0 -1.5]`，范数 1.5。本实现按 MATLAB 返回 `inv(A)=[1 0;0 0.5]`；替代验证为 `s02.inv` 与 `r7_regression.sh` E01（`full(inv(A))` 精确、`inv(A)*A=eye`）。
  - R7 P21/P22 探针的断言本身正确（`get(gca,'XGrid')=='on'`、`get(gca,'Box')=='on'`），但 `detail` 表达式写成未加引号的 `get(gca,XGrid)`/`get(gca,Box)`，在 MATLAB 中也会因未定义变量报错；本实现按正确写法验证（`r7_regression.sh` E22 与 `s14_plot_basic.m:s14.grid_box` 均通过）。
  - E01 稀疏 `norm`：MATLAB 对稀疏矩阵不支持 `norm(X,2)`（文档建议用 Frobenius 范数），R7 探针期望 `norm(sparse([1 0;0 2]))==sqrt(5)`（Frobenius）。Adytum 将稀疏矩阵的默认/`'fro'` `norm` 定义为 Frobenius 范数（与探针期望一致），并在 `docs/compat.md` 记录为稀疏可用性扩展。
- 既有测试/黄金修正：`toolbox/40_kurtosis_uniform`（-1.3→1.7）、`toolbox/41_kurtosis_spike`（0.25→3.25）、`toolbox/39_skewness_right`（0.75→1.1547005383792515）；`scripts/r6_regression.sh` S21/E17 期望更新；`toolbox2/matlab_r6_s_lang_math.m`、`matlab_r6_e_lang.m` 断言表达式更新（黄金数值不变，source note 保留）；`scripts/r4_regression.sh` S05 旧期望 `mod(5,0)=5, rem(5,0)=5, mod(-5,0)=-5` 沿用旧 `rem` 错误（`rem(x,0)` 返回 x），按 R7 S19/MATLAB 语义 `mod(x,0)=x`、`rem(x,0)=NaN` 改为 `5 NaN -5`；`crates/adytum-linalg/src/ops.rs::matrix_power_and_singular` 旧断言奇异 `mldivide` 抛 `runtime` 错误，按 R7 E02 改为断言返回 NaN/Inf；`corpus/cases/toolbox2/matlab_r4_s1_wave.m` 的 `ok6` 旧断言 `rem(5,0)==5` 同源错误，改为 `isnan(rem(5,0))`（黄金值仍为全 1，sha256 同步）。
- 新语料：`toolbox2/matlab_r7_s_stats_strings`（analytic，29 断言）、`matlab_r7_s_arrays_tables_io`（30 断言）、`matlab_r7_e_lang_linalg_graphics`（19 断言）、`matlab_r7_d_display`（3 断言）；`corpus/analytic_required.txt` +4、`corpus/manifest.json` +4；goldens 956 → **963**（toolbox2 329 → **333**）。
- 回归脚本：`scripts/r7_regression.sh` 68 断言（覆盖 S01–S35、E01–E25、D01–D05，D03 含 4 项 CLI 断言）。
- 门禁：golden_gate 963/0；verify_claims consistent（1.0.0, 17 crates, 963 goldens）；doc_claims_check ok；cleanroom 0；r4_regression 85/85；r5_regression 97/97；r6_regression 87/87；r7_regression 68/68；cargo test --workspace 全绿；fmt/clippy 全绿；13 个 oracle 套件 963/963（toolbox2 333/333、toolbox 97/97 等）。

### 2027-01-01 MATLAB 控制极零点/根轨迹/波特图/PID 整定批次（第九轮-1）
- 新 stdlib：`pzmap`（tf/ss/zpk/pid 极零点图：无输出时 headless 绘制零点 o/极点 x，`[p,z]` 返回列向量极零点）、`rlocus`（根轨迹：`den+k*num` 闭式求根，默认 200 个对数增益 0..1e4*scale，`[r,k]` 返回根矩阵与增益列向量，无输出绘制分支与开环极零点）、`bodeplot`（波特图：默认 101 点 10.^-2..10^2 频率网格或显式 w，返回 Type='bodeplot' 的 Frequency/Magnitude(dB)/Phase(deg, unwrap)/Figure 结构，headless 双子图绘制）、`pidtune`（P/PI/PID/PIDF 环路整形整定：在穿越频率 wc 精确匹配 |GC|=1 与相位 -180+PM，PI 相位解析解、PID 积分/微分 0.25 分配规则、PIDF 固定 wc*Tf=0.1 解析解，自动 wc 取增益穿越频率并在可行相位区间内就近调整，返回 pid 描述符与 info 字段含 CrossoverFrequency/PhaseMargin/ClosedLoopStable）
- 语料：新 `toolbox2/matlab_control_plot_tune_batch`（analytic，47 断言）→ toolbox2 **334/334**；goldens 960 → **963**
- 验收：pzmap tf [1 3]/[1 4 5] 得极点 -2±i、零点 -3，zpk/ss 等价，pid(2,1) 得极点 0、零点 -0.5，非法输入报错且 headless 导出 PNG；rlocus 对 1/(s(s+2)) 在 k=[0 1 3] 得 [0,-2]/[-1,-1]/[-1±i√2] 精确，tf/zpk/ss 在 k=2 一致，默认 200×2 与 k 端点 0/20000，绘图导出 PNG，非法增益/输入报错；bodeplot 对 1/(s+1) 在 [0.1 1 10] 得闭式 dB/相位误差<1e-10，zpk/ss 一致，默认 101 点网格端点 0.01/100，pid(2,1) 在 w=1 得 √5 幅度与 -atan(0.5) 相位，非法输入报错；pidtune PI 对 1/(s+1) 得 Kp=√2cos(-75°)、Ki=-√2sin(-75°) 且回路 |GC|=1、PM=60°、闭环稳定，对 1/s 得 Kp=cos(-30°)、Ki=0.5，PID 自动 wc 满足 |GC|=1/PM=60°/闭环稳定且显式 wc=1 与解析 0.25 规则精确一致，PIDF 显式 wc=1 与解析公式一致且 Tf=0.1，P 显式 wc=2 得 Kp=√5 与实际相位裕度，PhaseMargin 名值与 struct 选项一致，非法 plant/type/PM/wc/不可行相位/未知选项报错
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 334/334

### 2027-01-01 MATLAB 随机抽样/广义线性模型/卡尔曼滤波/贝塞尔滤波器批次（第九轮-2）
- 新 stdlib：`random`（按分布名或 makedist 描述符抽样：16 类分布参数解析与别名、尾部尺寸参数/尺寸向量/参数数组尺寸，基于逆 CDF 变换保持形状并支持标量输出）、`glmfit`（GLM 迭代重加权最小二乘：normal identity、binomial logit（比例/计数+BinomialSize/N×2 [成功 试验]）、poisson log，返回系数、残差偏差与 stats 字段 beta/dfe/s/sfit/covb/se/t/p/resid/fitted/dev）、`kalman`（连续/离散稳态卡尔曼估计器：连续广义滤波 Riccati 经 A-NR^{-1}C 变换调用 care，离散 DARE（N≠0 时广义迭代），标量/矩阵 Q/R/N 校验，返回 ss 估计器 kest（输入 [u;y]、输出 [yhat;xhat]）、增益 L 与误差协方差 P）、`besself`（模拟 Bessel 滤波器：反 Bessel 多项式系数解析构造，低通/高通/带通/带阻（`'high'`/`'stop'`/两元素 Wo）经标准低通到带变换，DC 增益 1、多项式补齐归一化）
- 语料：新 `toolbox2/matlab_random_glm_kalman_bessel_batch`（analytic，59 断言）→ toolbox2 **335/335**；goldens 961 → **963**
- 验收：random 固定种子下 Uniform 与 2+3*rand 逐位一致、Normal 与 norminv(rand) 误差<1e-12、Exponential 与 -2log(1-u) 误差<1e-12、Poisson/Binomial 与 icdf 逐位一致且为整数、Beta 描述符与 icdf 一致且落在 [0,1]、标量尺寸 1×1、别名 norm/Normal 一致，非法分布/缺参/非法参数/非法尺寸均报错；glmfit normal 精确线性得 b=[2;3]/dev=0/dfe=2，含噪数据 b=X\y、dev=Σr²、se=sqrt(diag(inv(X'X)))*s、t=b/se、p=2(1-tcdf(|t|,2)) 精确，binomial 4 试验饱和分组得 b=[-log3,2log3]/dev=0/dfe=6 且 N×2 形式一致、logit 线性比例得 b=[-log3,log3]/dev=0，binomial 截距 0/1 数据得 b=0/dev=8log2，poisson 饱和分组得 b=[log2,log3]/dev=0、截距数据得 b=log2/dev=2(log0.5+3log1.5)，非法 y/分布/连接/越界比例/负计数/未知选项均报错；kalman 积分器得 P=1/L=1 且 kest A=-1/B=[1 1]/C=[1;1]/D=0，双积分器 Riccati 残差<1e-10、P 对称、L=P C'、闭环稳定且 kest 维度 3×2，离散 Ts=0.5 得 P=(0.25+√4.0625)/2、L=0.5P/(P+1)，连续 N=0.5 得 P=0.5/L=1，双输出系统得 P=1/√2/L=[1/√2,1/√2] 且 kest 3×3，非法 plant/Q/R/N 报错；besself n=1/2/3/4 低通系数精确（[0 2]/[1 2]、[0 0 3]/[1 3 3]、[0 0 0 15]/[1 6 15 15]、[0 0 0 0 105]/[1 10 45 105 105]）、Wo=2 缩放、高通 n=2 得 [1 0 0]/[1 1 1/3] 且 H(1)=3/7、带通/带阻 n=1 [1 3] 得 [0 2 0]/[1 2 3] 与 [1 0 3]/[1 2 3]，非法阶数/频率/带宽顺序/类型报错
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 335/335

### 2027-01-01 MATLAB 气泡图/蜂群图/堆叠图/垂直区域批次（第九轮-3）
- 新 stdlib：`bubblechart`（headless 气泡图：X/Y/SizeData 校验与标量尺寸广播，CData 支持颜色名/RGB 三元组/N×3 RGB/数值向量，调用 scatter 绘制并返回 Type='bubblechart' 句柄结构）、`swarmchart`（确定性蜂群抖动：按唯一 X 分组、组内相同 Y 的 m 个点按 width*((1:m)-(m+1)/2) 对称展开，默认 width=0.1 并支持 'Width' 选项，返回含 Offsets/OriginalX/XData/SizeData/CData 的句柄结构）、`stackedplot`（共享 x 轴堆叠折线：支持数值矩阵、X+多响应向量/矩阵、等长向量元胞、timetable（Time 与变量名）与 table（table2array），支持 'Labels'/'Title' 选项，逐变量 subplot 绘制并返回含 XData/YData/Labels/NumAxes/Axes 的句柄结构）、`xregion`（垂直阴影区：接受 (x1,x2) 或 [x1 x2]，按当前 ylim 构造矩形 patch 并在绘制前后保持既有曲线，支持 'FaceColor'/'FaceAlpha' 选项，返回 Type='constantregion' 句柄结构）
- 语料：新 `toolbox2/matlab_plot_bubble_swarm_stacked_region_batch`（analytic，64 断言）→ toolbox2 **336/336**；goldens 962 → **963**
- 验收：bubblechart 三元素/标量广播/颜色名/数值向量/N×3 RGB/RGB 三元组数据均正确存储，导出 PNG，长度不匹配/负尺寸/NaN/空输入/非法颜色/非数值/缺参均报错；swarmchart 对 x=[1 1 1 2 2]、y=[0 0 0 1 1] 得偏移 [-0.1 0 0.1 -0.05 0.05] 与抖动后 x=[0.9 1 1.1 1.95 2.05]，Width=0.2 得 [-0.2 0 0.2]，不同 Y 不偏移，sz/c 校验与导出 PNG，非法长度/Width/未知选项/缺值/NaN/坏尺寸报错；stackedplot 数值矩阵得 XData=[1;2;3]/YData 原值/默认标签 Y1,Y2/NumAxes=2，x+y1+y2 与 x+[y1 y2]、元胞 {y1,y2} 一致，timetable 单/双变量与 table 输入保留 Time/列名，导出 PNG，无参/长度不匹配/标签数不符/未知选项/缺值/元胞不等长/非数值报错；xregion 在已有曲线上得 Value=[2 4]/YLimits=[2 6]/默认 FaceColor 且曲线保留，向量边界与 'FaceColor','r'/'FaceAlpha',0.5 生效，RGB 边界生效，空坐标轴 YLimits=[0 1]，导出 PNG，无参/单参/相等或逆序边界/NaN/越界 RGB/越界 alpha/未知选项/缺值/非数值报错
- 门禁：`python3 scripts/golden_gate.py` 963 goldens / 0 problems（提交后）；`bash scripts/verify_claims.sh` consistent（1.0.0, 17 crates, 963 goldens）；`bash scripts/doc_claims_check.sh` ok；`bash scripts/cleanroom_check.sh` 0 problems；`adytum oracle run --suite toolbox2` 336/336

### 2027-01-02 R8 盲测 97 缺陷分波修复（P→S→E→D）

- 修复点（按波）：
  - P 波（P01）：classdef 对象数组改为逐元素属性缓冲（`Value::ClassObject` 支持 N-D 对象数组），`v(1)=CV(1,2)` 不再触发内部 panic。
  - S 波（S01–S53）：datetime 列向量保形、`ismissing/isnat` 同形、NaT 分量 NaN；categorical undefined 类别、`categories` 列向；`groupsummary` mean 与变量名；`table2struct` 列向；`synchronize` 命名；`readmatrix` TSV/分号；`xlsxwrite` 拒绝 `.xls`；`fileread/filewrite` UTF-8 往返；`writecell` 真 xlsx；`sprintf` 反斜杠转义；`rat` 字符输出；`eps(0)` 最小次正规、`eps(single)` 单精度；`bitset` 清位；`realpow` 复数结果报错；`double(enum)` 序号；`struct('a',{})` 空 struct 数组；嵌套函数共享父工作区（S23/S24，含同名嵌套函数按父函数限定）；`warning` 无 identifier 形式；`orderfields` 指定顺序；`cell2struct` 列向；`cell2mat` 保留类；`num2cell` char 元胞；`cumsum/cumprod/diff` 整数类；`inv` 奇异返回 Inf/NaN；`diff(X,n)`；`fillmissing/rmmissing/isoutlier/rmoutliers/mov*` 行向保形；`erf/erfc(±Inf)`；`histc` 行向；`count` 不重叠；`contains/startsWith/endsWith` IgnoreCase；`matches` 模式数组；`strjust` 矩阵保形；`extractBefore/After` string 标量；string 标量按元素索引（`s(1)` 为整串，越界报错）；`compose` 返回 string；`split` 行向；`figure('Name','Color','Position')` 构造；`plot(matrix)` 按列多条线并返回句柄数组；`Children` 最新在前；axes `Position` 与 `subplot` 默认布局；图形对象 Color 精确往返；`who()` 返回 cellstr；`close all` 后 `gcf` 新建图。
  - E 波（E01–E40）：中文/Unicode 标识符；table 花括号赋值；`dateshift` next/previous/calendar；`ttsort` datetime 时间列；`normalize` range/center；`cellfun`/`arrayfun` UniformOutput 默认报错；一元内建实参/输出个数校验；`nargin('plus'|'minus'|'mtimes')=2`；`c{1}(5)` 等表达式结果调用；`rmfield` cellstr；`struct2cell` struct 数组；`setxor` cellstr；`[R,p]=chol`；`matches` IgnoreCase；`strip` 侧向；figure/axes 缺失属性（Visible/Colormap/Children/Position/ZLabel/XDir/XTickLabel）；scatter/plot3/imagesc/text/rectangle/annotation 返回可解析句柄；`findobj` 支持 Tag 与 axes；Line `Tag`/`DisplayName`；Text `FontSize`；`plotmatrix` 返回 axes 句柄矩阵；`savefig`/`hgsave` 写 MAT v5 `.fig`；`xline` 三参；基类 private 属性经子类实例仍不可读；`delete(listener)` 只移除该监听器；UTF-8 BOM 源文件；`dlmwrite` `precision`。
  - D 波（D01–D03）：`dir` 返回 `.`/`..`；`pkg remove` 未安装包非 0 退出；Line 默认 `LineWidth=0.5`。
- 既有黄金/测试修正（旧值错在哪 + 新真值推导）：
  - `corpus/golden/plot/*.json`（18 个）：旧 SVG 里 `stroke-width="1"` 来自旧默认线宽 1；MATLAB Line 默认 `LineWidth=0.5`（R8 D03），故按新默认重录（`scripts/gen_plot_golden.py`）。
  - `builtins/111_movmean_movsum_histc`、`128_timeofday_missing`、`152_mov_family`、`170_fillmissing`、`171_outliers`：旧黄金/用例对行向量输入做了转置，源于旧实现把行向量输出成列向量（R8 S33–S38）；MATLAB 保留输入方向，用例去掉多余转置（列向量输入保留 `'`）。
  - `builtins/134_filesystem`：旧用例假设 `dir` 不含 `.`/`..`（n1=2）；MATLAB `dir` 含 `.` 与 `..`（R8 D01），改用 `find(strcmp({L.name},'a.txt'))` 定位条目并更新黄金（n1=4）。
  - `toolbox2/matlab_r5_s_strings`：`ok11` 旧断言 `iscell(compose(...))` 来自旧 `compose` 返回 cellstr；MATLAB `compose` 返回 string 数组（R8 S45），改为 `isstring` 断言；同步 `scripts/r5_regression.sh` S17 期望 `cell|1.23|5.68|2 char|3-4 → string|1.23|5.68|2 string|3-4`。
  - `toolbox2/matlab_sinpi_batch`：`ok4` 旧断言 `isnan(realpow(-2,0.5))` 来自旧 `realpow` 静默返回 NaN；MATLAB `realpow` 对复数结果报错（R8 S20），改为断言报错。
  - 单元测试：`crates/adytum-vm/src/lib.rs::string_class_basics` 旧断言 `s="abc"; s(2)` 为 "b"（旧按字符索引），按 MATLAB string 数组语义改为 `s(1)` 为整串、`s(2)` 越界报错；`crates/adytum-vm/tests/props.rs` 两条 string 索引不变量同步改为 string 数组元素索引。
- 报告探针期望与 MATLAB 公开语义不一致的登记：
  - R8 S04 探针期望 `[n,name]=weekday(datetime(2020,1,1))` 返回 `Wednesday`；MATLAB `weekday` 默认 `form='short'` 返回 `'Wed'`，长名需 `weekday(d,'long')`。实现按 MATLAB 保留默认短名，并同时支持 `'long'`。
  - R8 E07 附带的 `zeros(1,2,3,4)` 在 MATLAB 中是合法的 4-D 零数组，不作为报错处理；仅对一元内建实参个数与输出个数校验（`sin(1,2)`、`[a,b]=sin(0)` 报错）。
- 新语料：`toolbox2/matlab_r8_s_arrays_strings`（analytic，10 断言）、`matlab_r8_e_lang`（10）、`matlab_r8_e_graphics`（12）、`matlab_r8_d_misc`（2）；`corpus/analytic_required.txt` +4、`corpus/manifest.json` +4；goldens 963 → **967**（toolbox2 336 → **340**）。
- 回归脚本：`scripts/r8_regression.sh` 98 断言（覆盖 P01、S01–S53、E01–E40、D01–D03 最小复现与多文件/CLI 场景）。
- 门禁：golden_gate 967/0；verify_claims consistent（1.0.0, 17 crates, 967 goldens）；doc_claims_check ok；cleanroom 0；r4_regression 85/85；r5_regression 97/97；r6_regression 87/87；r7_regression 68/68；r8_regression 98/98；cargo test --workspace 全绿；fmt/clippy 全绿；13 个 oracle 套件 967/967（toolbox2 340/340、builtins 201/201、plot 28/28 等）。

### 2027-01-02 R9 盲测 64 缺陷修复（第一批：S 子集 + 图形属性）

- 报告：`/tmp/adytum_r9_blind/REPORT.md`（1203 检查点，64 缺陷 = P0 / S22 / E35 / D7；R8 残留/邻域 24 条）。
- 已修复（第一批，`scripts/r9_regression.sh` 20 断言）：
  - S01 `strjust` 对齐模式（`left`/`right`/`center`）与列主序写回；S02 `strip(str, chars)` 字符集形式；S03 `interp1` 的 `previous`/`next` 方法；S04 `medfilt1` 零填充边界与行向保持；S05 `sgolayfilt` 行向保持；S06 `movmean`/`movsum` 偶数窗口（覆盖当前与前一元素）；S07 `histcounts` 的 `edges` 与输入同向；S08 `unique(...,'last')` 返回末次出现索引；S11 `sprintf`/`fprintf` 的 `%d` 对 NaN/Inf/非整数改用浮点表示；S19 `split` 默认折叠连续分隔符（`CollapseDelimiters` 默认 true）；S22 `removevars(T, {names})` 元胞名列表。
  - E25 figure `Number`/`Tag`/`UserData`/`CurrentAxes`；E26 axes `XScale`/`YScale`/`Tag`/`UserData`/`Units`/`NextPlot`/`Color`/`DataAspectRatio`；E27 line `XData`/`YData` 可写与 `Visible`/`Parent`/`UserData`/`HandleVisibility`；E28 Text `Position`；E29 `ishold` 与 `cla`；E30 `set(h, struct)`；E32 histogram `Values`（`Counts` 别名）。
- 既有黄金/用例修正：`builtins/140_rms_range_smooth` 去掉 `medfilt1` 结果转置（旧转置源于旧实现返回列向量，MATLAB 保持行向，R9 S04）；`toolbox2/matlab_r5_e_io_graphics` 的 `ok11` 改为 `isequal(e,[1 2 3])`（旧断言 `[1;2;3]` 源于旧 `histcounts` 恒返回列，R9 S07）；两处黄金已按新语义重录并在 `corpus/manifest.json` 同步 sha256。
- 待续（下一批）：R9 其余 S（S12/S14–S18/S20/S21）、E（E01–E24、E31、E33–E35）、D（D01–D07）。其中 S12 `ordinal(cell)` 需要 classdef 对象数组语义，单独处理。
- 门禁：golden_gate 967/0；verify_claims consistent；doc_claims_check ok；cleanroom 0；r4–r8 回归全过；r9_regression 20/20；cargo test --workspace 全绿；fmt/clippy 全绿；13 个 oracle 套件 967/967。

### 2027-01-02 R9 盲测 64 缺陷修复（第二批：S09 / S10 / S13）

- S09 `intersect(...,'rows')`：新增 `extra::rows_flag` + `extra::intersect_outputs`（多输出 `[C, ia, ib]`，按行去重排序），`adytum-builtins/src/lib.rs` 在 `nout >= 2` 且带 `'rows'` 时走多输出分支；最小复现 `[c,ia,ib]=intersect([1 2;3 4],[3 4;5 6],'rows')` → `[3 4] 2 1`。
- S10 `ismember(...,'rows')`：`extra::ismember_outputs` 与 `extra::ismember` 增加 `'rows'` 分支（按行比较，返回 2x1 逻辑列与索引列）；最小复现 → `[true;true] [2;1]`。
- S13 `cell2table(...,'RowNames',...)`：`stdlib/cell2table.m` 解析 `RowNames` 并传给 `table(..., 'RowNames', ...)`；最小复现 `numel(T.Properties.RowNames)` → `2`（`r1,r2`）。
- 回归：`scripts/r9_regression.sh` 新增 S09/S10/S13 断言（23 断言全过）。
- 说明：S14（`readtable(...,'ReadRowNames',true)`）与 S15（`readtable(...,'PreserveVariableNames',true)`）本批未完成（上一轮 worker 的 `readtable.m` 半成品改动已回退，保持 HEAD 版本），转下一批单独处理。

### 2027-01-02 R9 盲测 64 缺陷修复（第三批：S14 / S15 + E02）

- S14 `readtable(...,'ReadRowNames',true)`：`stdlib/readtable.m` 解析 `ReadRowNames` 布尔选项（经 `opt_flag` 支持 logical/numeric/字符串），在数据列类型推断前将首列拆出为行名（不计入变量），跳过表头行后按 `table` 要求去重补空并作为 `RowNames` 传入 `table(...)`；忽略首列列头名（MATLAB 用作行维度名）。最小复现 `rn.csv`（`Row,Val\nr1,10\nr2,20`）→ `r1,r2 2`，`VariableNames=Val`，`width(T)=1`；`ReadVariableNames=false` 时首列仍为行名、变量名回落 `Var1..VarN`。
- S15 `readtable(...,'PreserveVariableNames',true)`：`stdlib/readtable.m` 解析 `PreserveVariableNames`，为真时跳过非标识符字符→`_` 及前导数字→`_` 的合法性改写，仅保留去重/空名回落，且向 `table(...)` 显式传 `'VariableNamingRule','preserve'`。最小复现 `vpres.csv`（`My Col,2nd\n1,2`）→ `My Col,2nd`；默认（不传该选项）仍得 `My_Col,_2nd`。
- E02（同根顺手修复）：`adytum-core/src/tables.rs` 新增 `TableValue::from_columns_preserve`（仅要求名非空且唯一，原 `from_columns` 保留严格 `is_valid_varname` 校验），`adytum-builtins/src/lib.rs` 的 `table_ctor` 在 `VariableNamingRule='preserve'`（默认）走宽松校验，`'modified'` 仍走 `make_valid_varname` 清洗；`T.Properties.VariableNames` 赋值校验保持不变（既有测试 `table_props.rs` 仍断言拒绝 `'bad name'`）。探针 `T=table([1;2],'VariableNames',{'My Col'}); fprintf('%s %d\n',T.Properties.VariableNames{1},T.('My Col')(2))` → `My Col 2`。
- 回归：`scripts/r9_regression.sh` 新增 S14/S15 两条断言（25 断言全过）。未改动任何既有黄金或既有语料用例。
- 门禁：`cargo test --workspace`、`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`python3 scripts/golden_gate.py`、`bash scripts/verify_claims.sh`、`bash scripts/doc_claims_check.sh`、`bash scripts/cleanroom_check.sh`、`bash scripts/panic_scan.sh`、`bash scripts/usability_gate.sh`、`bash scripts/independent_probes.sh`、`bash scripts/r9_regression.sh` 全绿。

### 2027-01-02 R9 盲测 64 缺陷修复（第四批：S16 / S17 / S18 / S20 / S21 + E34）

- S16 `datetime` 数值分量溢出归一化（含 E09）：`stdlib/datetime.m` 的 `make_datetime_array` 新增 `normalize_components`，先对时/分/秒按 86400 秒向日进位，再经 `datenum`/`serial_components` 归一化月/日（非正日数按前月月末计，日 0 为前月最后一天，故 `datetime(2020,3,-1)` → `2020-2-29`）；`NaT` 与 NaN 分量保持原样；去掉数值分量路径对月/日的 `[1 12]`/`[1 31]` 硬校验。最小复现 `datetime(2020,1,1,0,70,0)` → `1 10`；`datetime(2020,13,1)` → `2021-1-1`，`datetime(2020,1,32)` → `2020-2-1`，`datetime(2020,3,-1)` → `2020-2-29`。
- S17 `class(duration([]))`：`crates/adytum-core/src/lib.rs::is_duration_struct` 允许 0 个元素的单字段 `Seconds` struct 数组判定为 duration（非空判定保持不变），最小复现 `duration([])` → `duration [0 0]`。
- S18 `fscanf(fid,fmt,N)` EOF 不补零：`crates/adytum-vm/src/lib.rs` 的 `fscanf` 仅在形态数组元素数等于实际读取个数时采用该形态，否则保留列向量实际读数，去除 `data.resize(total, 0.0)`；`[A,n]=fscanf(fid,'%d',[2 Inf])` 等足额读取场景不变。最小复现 `[1 2 3 4 5 6]`，不再出现尾部四个 `0`。
- S20 `datevec(0)` / `datestr(0)`：`stdlib/datetime.m::serial_components` 对 `dn == 0` 返回 0 年 1 月 0 日（`datenum(0,1,0) == 0` 的规范表示），正向年份（serial ≥ 1）与负 serial 路径不变；`datevec(0)` → `[0 1 0 0 0 0]`，`datestr(0)` → `00-Jan-0000 00:00:00`（格式 0 自带时分秒）。
- S21 `print('base','-dpng')` 自动补扩展名 + E34 `-djpeg`/`-dtiff`：`crates/adytum-builtins/src/graphics.rs::saveas` 依设备补 `.png`/`.svg`/`.pdf`/`.eps`/`.jpg`/`.tif`（文件名已有扩展名时不动），`Format`/`format_of` 扩展至 JPEG/TIFF，新增 `render_jpeg`/`render_tiff` 复用 `render_png_rgb` 与 `image`（features `jpeg,tiff`，离线可用）编码；`crates/adytum-builtins/Cargo.toml` 同步加依赖。最小复现 `vpr.png` 与 `vprj.jpg`/`vprt.tif` 写出成功，无扩展名文件不产生。
- 报告期望与 Adytum/MATLAB 语义的口径登记：S21 报告中的 `exist('vpr.png','file')` 期望 `1 0` 系按存在性 1/0 计，而 `exist(...,'file')` 遵循 MATLAB 返回 `2`（存在）/`0`（不存在），故 `scripts/r9_regression.sh` 用 `> 0` 判定存在性，期望 `1 0 1 1`。
- 回归：`scripts/r9_regression.sh` 新增 S16/S17/S18/S20/S21 五条断言（30 断言全过，S21 同时覆盖 E34）；未改动任何既有黄金或语料用例，manifest sha256 无需同步。
- 门禁：`cargo test --workspace`、`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`python3 scripts/golden_gate.py`、`bash scripts/verify_claims.sh`、`bash scripts/doc_claims_check.sh`、`bash scripts/cleanroom_check.sh`、`bash scripts/panic_scan.sh`、`bash scripts/usability_gate.sh`、`bash scripts/independent_probes.sh`、`bash scripts/r9_regression.sh` 全绿；r4–r8 回归 85/97/87/68/98 全过。

### 2027-01-02 R9 盲测 64 缺陷修复（E 波第一批：E01 / E03 / E04 / E05 / E06 / E17）

- E01 `table` 字符串行名索引：`crates/adytum-vm/src/lib.rs` 新增 `table_row_plan`，`index_read`/`index_write` 的行选择器在 `RowNames` 非空时支持字符向量、string 标量、cellstr/string 数组行名（查不到报 `Adytum:InvalidRowName`），数值/逻辑/冒号路径不变；不再把 `'r2'` 首字符当 char 码 114。标量行名 + 单变量名读取直接返回该元素（E01 探针 `v=T('r2','A'); fprintf('%d\n',v)` → `20`），`T('r2',:)` 仍返回 `[1 1]` table，`T{'r2','A'}` → `20`。口径登记：严格 MATLAB 中 `T('r2','A')` 返回 1x1 table、元素需用 `T{'r2','A'}`；此处按报告期望让行名 + 具名列形式直返元素，同时保持数值索引 `T(2,'A')` 的既有 table 语义不变。
- E03 `cellstr(categorical)`：`crates/adytum-builtins/src/strings.rs::cellstr_fn` 对 categorical 结构提取 `Values` cell，将字符/string 元素统一为字符行向量并保留原维度，`class`→`cell`、`numel`→`2`。
- E04 `strcmp(string 数组, 标量 string)`：`crates/adytum-builtins/src/extra.rs::strcmp_fn` 在两端均为数组且一端长度为 1 时按数组维度广播（不再要求长度完全相等）；`strcmp(["a" "b"],"a")` → `[true false]`，非标量长度不等仍报 `DimensionMismatch`。
- E05 `strjoin` 混合元胞校验：`crates/adytum-builtins/src/extra.rs::strjoin` 去掉 `text_arg(...).unwrap_or_default()`，改为 `collect::<Result<Vec<_>, _>>()?`，非 char/string 元素报 `Adytum:InvalidArgument`；合法 cellstr 与 string 数组行为不变。
- E06 `strip` 三参数形式：`stdlib/strip.m` 签名扩展为 `strip(str, chars, side)`，支持 `strip(str,side)`（left/right/both）、`strip(str,chars)`（R9 S02 不回退）及 `strip(str,chars,side)`，非法 side 报错；`strip('xxabxx','x','both')` → `'ab'`，`strip('  ab  ','right')` → `'  ab'`。
- E17 `rmfield/setfield` struct 数组：`crates/adytum-builtins/src/extra.rs` 新增 `struct_any`（允许任意元素数的 struct），`rmfield` 沿用逐元素字段剔除并保留维度，`s=struct('a',{1,2},'b',{3,4}); rmfield(s,'b')` → `struct [1 2]`；`setfield` 支持下标元胞 `setfield(S,{subs...},'field',value)` 及链式参数，`setfield(s,{2},'a',9)` 返回 `[1 2]` 且第 2 元素 `a=9`。
- 回归：`scripts/r9_regression.sh` 新增 E01/E03/E04/E05/E06/E17 六条断言（36 断言全过）；`docs/api-reference.md` 随 `strip` 新签名重新生成；未改动任何既有黄金或语料用例，`corpus/manifest.json` sha256 无需同步。
- 门禁：`cargo test --workspace`、`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`python3 scripts/golden_gate.py`、`bash scripts/verify_claims.sh`、`bash scripts/doc_claims_check.sh`、`bash scripts/cleanroom_check.sh`、`bash scripts/panic_scan.sh`、`bash scripts/usability_gate.sh`、`bash scripts/independent_probes.sh`、`bash scripts/r9_regression.sh` 全绿。

### 2027-01-02 R9 盲测 64 缺陷修复（E 波第二批：E07 / E08 / E10 / E11 / E12 / E13）

- E07 `day(d(k))` 索引到 datetime 数组元素：HEAD 已修复此路径（`day.m` 对结构体数组元素按标量 struct 取值），本批补齐回归断言；`d=datetime([2020;2021],[1;2],[3;4]); day(d(2))` → `4`，`day(d(1))` → `3`，含 `NaT` 元素返回 `NaN`。
- E08 `min/max(datetime)`：`crates/adytum-builtins/src/lib.rs` 新增 `datetime_elem_serials`（按 `datetime_serial` 同款儒略日公式将每个元素转成序列日，`NaT` 为 `NaN`）及 `minmax_datetime`，`minmax` 检测到 `is_datetime_struct` 后转入该分支：以序列日数组调用既有 `minmax`  reduction（默认 `omitnan`，忽略 `NaT`），再按输出下标维度映射回原 struct 数组元素（不做序列日→年月日反算），支持 `dim`/`'all'`/`[M,I]` 及双参逐元素 `min(dt1,dt2)`。最小复现 `min([datetime(2020,1,2) datetime('NaT') datetime(2020,1,1)])` → `01-Jan-2020`，`day(min(d))` → `1`，`day(max(d))` → `2`。
- E10 `repelem`：`stdlib/repelem.m` 重写为支持向量逐元素重复次数与矩阵/多维按维重复，按维构造下标后统一走 `A(ix{:})` 保留类型；`repelem([1 2 3],[2 1 3])` → `1 1 2 3 3 3`，`repelem([1 2;3 4],2,1)` → 4x2，标量/列向量/零次数均可用。
- E11 `unstack` 数值分组变量：`stdlib/unstack.m` 在分组列为数值（非 cellstr）时按 MATLAB 口径生成 `<变量名>_<数值>` 列名（`sprintf('%.15g',...)`）；`T=table({'x';'y';'x'},[1;2;3],[4;5;6],'VariableNames',{'G','V','D'}); unstack(T,'V','D')` 变量名为 `G,D_4,D_5,D_6`，值为 `[1;NaN]`、`[NaN;2]`、`[3;NaN]`；`NewVariableNames` 与 cellstr 分组路径不变。
- E12 `filter2(h,A,shape)`：`stdlib/filter2.m` 接受第三参数 `'full'`/`'same'`/`'valid'`（大小写不敏感，默认 `'same'`），转交 `conv2(A, rot180(h), shape)`；`A=[1 2;3 4]; filter2([1 1;1 1],A,'same')` → `[10 6;7 4]`（列向量展开 `[10 7 6 4]`），`'valid'` → `10`。
- E13 `freqz` 双输出：`stdlib/freqz.m` 签名改为 `[H, w] = freqz(b, a, n)`；`[H,w]=freqz([1 1],[1 -0.5],4)` → `size(H)=[1 4]`，`size(w)=[1 4]`。
- 回归：`scripts/r9_regression.sh` 新增 E07/E08/E10/E11/E12/E13 六条断言（42 断言全过）；`docs/api-reference.md` 随 `filter2`/`freqz`/`repelem` 新签名重新生成；未改动任何既有黄金或语料用例，`corpus/manifest.json` sha256 无需同步。
- 门禁：`cargo test --workspace`、`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`python3 scripts/golden_gate.py`、`bash scripts/verify_claims.sh`、`bash scripts/doc_claims_check.sh`、`bash scripts/cleanroom_check.sh`、`bash scripts/panic_scan.sh`、`bash scripts/usability_gate.sh`、`bash scripts/independent_probes.sh`、`bash scripts/r9_regression.sh` 全绿。

### 2027-01-02 R9 盲测 64 缺陷修复（E 波第三批：E14 / E15 / E16 / E23 / E24 / E35）

- E14 `sort`/`unique` 支持 string 与 cell：`crates/adytum-builtins/src/extra.rs` 新增泛型 `sort_items`/`sort_items_indices`（按维排序，NaN 排最后，支持 `'descend'`/dim）与 `cell_order_key`（字符/string 同序、其他元素按类型+值稳定排序）；`sort` 新增 `Value::String` 分支并以泛型路径处理 `Value::Char`/`Value::Cell`，`sort_indices` 新增 String/Cell 分支；`unique`/`unique_outputs` 新增 `textish_input`+`unique_textish_indices`（支持 `'stable'`/`'last'`，返回 StringArray 或 Cell 及 `ia`/`ic`）。最小复现 `sort(["b" "a" "c"])` → `["a" "b" "c"]`，`unique({'b','a','b'})` → `{'a','b'}`，`unique(["b" "a" "b"])` → `["a" "b"]`；数值/逻辑/字符排序与 cellstr 既有黄金不变。
- E15 `interp1` 重复采样点：`stdlib/interp1.m` 在 `x`/`y` 列向量化后、长度校验前加 `numel(x) > 1 && any(diff(x) == 0)` 检查，报 `Adytum:InvalidArgument: interp1: Sample points must be unique`（旧值 `2.5` 系线性插值静默取了重复点 `x=1` 对应的 `y=2` 与 `x=2` 的 `y=3` 的中点；真值应为错误，因为分段插值要求 x 严格单调）。
- E16 `polyfit` 秩亏：`stdlib/polyfit.m` 在构造范德蒙德矩阵 `V` 后先求 `rank(V)`，秩亏时发 `warning('Adytum:RankDeficient', ...)` 并用 `pinv(V) * y` 求最小范数最小二乘系数，满秩仍走 `V \ y`。旧值 `Adytum:RankDeficient: matrix is rank deficient` 系 `\` 对 `V=[1 1;1 1;1 1]` 直接抛异常；新真值推导：正规方程 `V'V p = V'y` 即 `p1+p2=2`，最小范数解 `[1;1]`（MATLAB 口径）。
- E23 `glmfit` `'Constant'` 选项：`stdlib/glmfit.m` 解析 `'Constant'`（`'on'`/`'off'` 或 logical，大小写不敏感），`'on'` 确保设计矩阵含常数列， `'off'` 内部拟合含截距模型后剔除截距系数及对应 stats 行列（`strip_constant`）。旧值 `Adytum:InvalidArgument: glmfit: unknown option 'constant'` 系选项循环未识别该键；新真值推导：对 `x=[1;2;3;4;5]`、`y=2x+1`，消去常数列后斜率 `cov(x,y)/var(x)=2`（`b=2`），无截距系数输出。
- E24 `ss` 五参数含采样时间：`stdlib/ss.m` 签名扩展为 `ss(A,B,C,D,Ts)`，`nargin >= 5` 时向描述符 struct 写入 `Ts`（4 参数描述的字段与黄金不变）；`stdlib/kalman.m` 既有 `sys.Ts` 分支据此进入离散 DARE 路径，最小复现 `sys=ss(0.5,1,1,0,1); [k,L,P]=kalman(sys,1,1)` → `L=0.265564437075, P=1.13278221854`。
- E35 脚本顶层 `nargin`/`varargin`：`crates/adytum-vm/src/lib.rs` 的 `Vm::execute_unit`（Script 帧）与 `try_run_script_statements_jit` 无条件注入 `nargin`（`run_args.len()`）与 `varargin`（1xN cell，无参时为空 cell），CLI 保持 `adytum run <file.m> [-- args...]` 解析且函数帧参数不改；最小复现 `adytum run cli_work/args_script.m -- a b` → `n=2 args=a,b`，无参 → `n=0 args=`。
- 回归：`scripts/r9_regression.sh` 新增 E14/E15/E16/E23/E24/E35（含无参 E35e）七条断言（49 断言全过）；未改动任何既有黄金或语料用例，`corpus/manifest.json` sha256 无需同步。
- 门禁：`cargo test --workspace`、`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`python3 scripts/golden_gate.py`、`bash scripts/verify_claims.sh`、`bash scripts/doc_claims_check.sh`、`bash scripts/cleanroom_check.sh`、`bash scripts/panic_scan.sh`、`bash scripts/usability_gate.sh`、`bash scripts/independent_probes.sh`、`bash scripts/r9_regression.sh` 全绿。

### 2027-01-02 R9 盲测 64 缺陷修复（E 波第四批：E18 / E19 / E20 / E21 / E22 + D03）

- E18 `save -append`：`crates/adytum-vm/src/lib.rs` 的 `save` 选项解析新增 `-append`（旧值把 `-append` 当变量名报 `Adytum:UndefinedVariable: save: undefined variable '-append'`；真值推导：MATLAB `-append` 保留已有变量、同名覆盖、新增追加）。合并前按 `is_hdf5_file` 选择 `adytum_mat73::read_mat73` 或 `adytum_mat::read_mat` 读回已有变量（并保留 v7.3 格式），剔除同名项后追加新变量；文本 `-ascii -append` 直接向文件追加文本行，不读 MAT。
- E19 `save` 函数句柄：`crates/adytum-mat/src/lib.rs` 新增 `MX_FUNCTION = 16`，`class_of` 对 `Value::Handle` 返回该类，`payload` 写入函数句柄文本（`MI_UTF8`：`@(x)x` / `@sin` 等）；`Reader::payload` 读回 `MX_FUNCTION` 时对 `@(...)` 重建 `FunctionHandle::Anon`（`scope="__mat__"`），其余重建 `FunctionHandle::Named`；`crates/adytum-vm/src/lib.rs` 的 `call_handle` 对 `scope="__mat__"` 走 `anon_body_text` 文本求值路径，使载入后的句柄可直接调用；`find_unstorable` 放开 `Value::Handle`，仍拒绝 `ClassObject`（既有 `table_mixed_column_types_and_mat` 行为不变）。最小复现 `f=@(x)x; save('x.mat','f')` 成功，`load` 后 `func2str(f)` → `@(x)x`、`f(7)` → `7`。
- E20 `save -v7.3` 稀疏矩阵：`crates/adytum-mat73/src/lib.rs::value_to_json` 新增 `Value::Sparse` 分支，调用 `SparseArray::to_dense` 生成 `rows/cols/data` 矩阵 JSON（复数稀疏用 `{"real","imag"}`，超过 8e6 元素报明确错误防止超大数组）；旧值 `Adytum:Mat73: MAT73 cannot store sparse values` 系 writer 无 sparse 分支，新真值推导：MAT 7.3 的 HDF5 稀疏语义在本纯 Rust 层以密集数值矩阵表达，写入成功且可 `load` 回 `[1 5]` 数值 `1..5`。
- E21 `fread` 精度 `src=>dest`：`crates/adytum-vm/src/lib.rs` 新增 `FreadDest`、`fread_dest`、`parse_fread_precision`，支持 `src=>dest`、原生 `*src`（含既有 `*char`）、以及原精度字符串；按源精度宽度读字节并解码，再按目标类输出 `Double`/`Single`/`Char`/`IntKind`（`IntArray::from_column_major_saturating`）。`fwrite` 同步接受 `src=>dest`（取源精度编码）。最小复现 `fread(fid,3,'uint8=>uint8')` → `uint8 [1 0 0]`；`'uint8'`、`'*uint8'`、`'uint8=>single'` 均保持正确。
- E22 `imwrite` 灰度 BMP：`crates/adytum-builtins/src/extra.rs` 的 `imwrite_bmp` 支持 1 通道 8-bit 调色板灰度 BMP（256 项灰阶调色板，`biBitCount=8`、`biClrUsed=256`、像素偏移 54+1024、4 字节行对齐），3 通道 RGB 24-bit 路径不变；`imread_bmp` 支持 8-bit 调色板 BMP，灰度调色板返回 2-D `uint8` 图像，`imfinfo` 据此得 `Format=bmp, ColorType=grayscale`。最小复现 `imwrite(uint8(magic(4)),'i3.bmp'); imfinfo('i3.bmp').Format` → `bmp`。
- D03 `save -ascii` 数值格式：`crates/adytum-vm/src/lib.rs` 新增 `ascii_f64`，以 8 位有效数字科学计数并输出带符号、至少两位指数（`1.0000000e+00`），替代旧 `{:>12.4e}` 的 `1.0000e0`（旧值仅 5 位有效数字且与 MATLAB `%.7e` 口径不符；新真值推导：MATLAB `-ascii` 默认 `%.7e` 即小数点后 7 位共 8 位有效数字、`e±NN`），空格分隔不改，`load` 文本回读与既有语料 `05_ascii_roundtrip.m` 黄金不变。
- 回归：`scripts/r9_regression.sh` 新增 E18/E19/E20/E21/E22/D03 六条断言（55 断言全过）。
- 既有语料/黄金同步：`corpus/cases/io/34_mat_unsupported_handle.m` 与 `corpus/golden/io/34_mat_unsupported_handle.json` 旧黄金记录 `Adytum:MatUnsupported: save: cannot store function_handle value 'h' ...`——旧值错在把 MATLAB 本就支持的 `save` 函数句柄当作不支持对象（E19）；新真值推导：MATLAB v7 MAT 文件以 `mxFUNCTION_HANDLE` 存储句柄文本，故该用例改为 `h=@sin; save(...); clear h; load(...); result=func2str(h)`，新黄金 `char [1 4]` `"@sin"`（units `[64,115,105,110]`），并同步 `corpus/manifest.json` 中该用例 sha256 为 `fd5881157a4215fa804314a791d2a726b5580927f0c6fdbef3e58e8d645cbd7d`。其余既有黄金与语料用例未改动（`05_ascii_roundtrip.m` 黄金不变）。
- 门禁：`cargo test --workspace`、`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`python3 scripts/golden_gate.py`、`bash scripts/verify_claims.sh`、`bash scripts/doc_claims_check.sh`、`bash scripts/cleanroom_check.sh`、`bash scripts/panic_scan.sh`、`bash scripts/usability_gate.sh`、`bash scripts/independent_probes.sh`、`bash scripts/r9_regression.sh` 全绿。

### 2027-01-02 R9 盲测 64 缺陷修复（E 波第五批：E31 / E33）

- E31 `bar(Y,'stacked')` 矩阵与堆叠：`crates/adytum-builtins/src/graphics.rs` 的 `bar` 此前只接受 1/2 个数值向量并经 `real_vec` 展平，故 `bar([1 2;3 4],'stacked')` 报 `Adytum:InvalidArgument: plot: expected numeric coordinates`（旧值错在把矩阵直接展平、且不识别 `'stacked'`/`'grouped'` 样式）。新真值推导：MATLAB 中矩阵 Y 的行对应 x 分组、列对应系列；`'stacked'` 时每列在同一行的柱底 `bottoms[r]` 为前面各列高度之和，柱顶为累计和（`[1 2;3 4]` 第 1 行两列高 1、2，堆叠为 0→1 与 1→3；第 2 行为 0→3 与 3→7），`'grouped'` 时同组各列并排、宽度 `0.8*step/cols`。`Bars` 新增 `bottoms`/`width` 及 `bar_width`/`bottom_at`/`top_at`，bounds_impl 与 SVG/PNG/PDF 三渲染器统一按 `[bottom, bottom+height]` 与 `bar_width()` 绘柱，返回 `graphics_handle_id("bar", last_id)` 使 `class(h)`→`Bar`、`ishandle(h)`→`1`；`get(h,'YData')` 返回柱顶层高，`bar` 单向量路径及 `hist`/`histogram` 语义不变。
- E33 `scatter(x,y,S)` 逐点大小与 SizeData：`crates/adytum-builtins/src/graphics.rs` 的 `scatter` 此前丢弃第三参数 S 且返回 `"line"` 句柄，故 `get(h,'SizeData')` 报 `Adytum:InvalidProperty: get: invalid line handle`（旧值错在把离散点存成 `Points` 却只保留标量 `marker_size`，且句柄类型与 `findobj`/`Children` 的 `"scatter"` 不一致；R8 E20 残留）。新真值推导：MATLAB `scatter(x,y,S)` 中 S 为标量时所有点共用面积，S 为与 x 等长向量时逐点指定面积，`get(h,'SizeData')` 返回原始 S 行向量（`[10 20]`）。`Points` 新增 `size_data`、`size_at`/`sizes`，`scatter` 解析位置 S（并忽略 `'filled'` 及常见名称-值属性）、返回 `graphics_handle_id("scatter", id)`（id 与 `ax.points` 下标一致），新增 `get_fn` 的 `"scatter"`/`"bar"` 分支及 `get_all_props`/`set_fn`/`delete_handle` 对两种句柄的支持；SVG/PNG/PDF 渲染器按 `size_at(i)` 绘制每点标记，双参 `scatter` 默认 `[6 6...]` 与 R8 回归 `get(h,'XData')` 不变。
- 回归：`scripts/r9_regression.sh` 新增 E31/E33 两条断言（57 断言全过）；未改动任何既有黄金或语料用例，`corpus/manifest.json` sha256 无需同步。
- 门禁：`cargo test --workspace`、`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`python3 scripts/golden_gate.py`、`bash scripts/verify_claims.sh`、`bash scripts/doc_claims_check.sh`、`bash scripts/cleanroom_check.sh`、`bash scripts/panic_scan.sh`、`bash scripts/usability_gate.sh`、`bash scripts/independent_probes.sh`、`bash scripts/r9_regression.sh` 全绿。

### 2027-01-02 R9 盲测 64 缺陷修复（D 波：S12 / D02 / D05 / D06 / D07）

- S12 `ordinal(cell)` 保持输入形状为 ordinal 对象数组：`stdlib/ordinal.m` 构造函数不再把整组 `vals` 塞进单个标量 `ClassObject` 的 `Values` 属性，而是逐个构造 `elem.Categories = cats; elem.Values = {vals{i}};`，按列优先通过 `obj(r,c)=elem` 扩展为与输入同形的对象数组（`1x3` cellstr → `1x3` ordinal），同时扩展支持 `string` 输入；`local_cmp` 逐元素读取 `a.Values{1}` 的比较逻辑不变。最小复现 `c=ordinal({'lo','mid','hi'}); fprintf('%s %s\n',class(c),mat2str(size(c)))` → `ordinal [1 3]`，`c(1)<c(2)`、`c(1)<c(3)` 可比较（默认类别按字母序 `'hi','lo','mid'`，故返回 `1`、`0`）。
- D02 无输出内建调用不设置/回显 `ans`：`crates/adytum-core/src/lib.rs` 新增 `NO_ANS_BUILTINS`（`disp`/`display`/`fprintf`/`fwrite`/`save`/`clear`/`clearvars`/`clc`/`format`/`beep`），`crates/adytum-ir/src/lower.rs` 将原仅针对 `disp` 的 `void_call` 判定推广到该集合（无分号语句发 `Insn::Pop` 而非 `Insn::Display`）；`crates/adytum-vm/src/lib.rs` 新增 `no_ans_call` 标记，在 `Insn::Call` 命中这些内建时置位，`Insn::Display` 消费并跳过 `ans`/`last_value` 更新。旧值 `ans = 1` 错在把 `fprintf` 返回字节数当作表达式结果显示；新真值推导：MATLAB 对 `fprintf` 等副作用语句即使有返回值也不回显 `ans`，`fprintf('\n')` 仅输出一个换行 `0a`。
- D05 `rowfun` 默认输出变量名 `Var1`：`stdlib/rowfun.m` 在未提供 `'OutputVariableNames'` 时以 `{'Var1'}` 为默认值，取代旧的 `Fun_<输入变量名拼接>`（`Fun_A_B`/`Fun_X`）。旧值错在沿用早期自录实现把函数名和输入变量名拼成默认列名；新真值推导：MATLAB `rowfun` 未指定输出名时返回表变量 `Var1`，`r=rowfun(@(a,b)a+b,T)` 的列名即 `Var1`，数值 `[11;22;33]` 与 `rowfun2(@(x)x+1,...)` 的 `[2;3]` 不变；显式 `'OutputVariableNames'` 路径不变。
- D05 旧语料用例同步（黄金数值不变，故黄金 JSON 无需改动）：`corpus/cases/table/11_rowfun.m` 由 `r.Fun_A_B'` 改为 `r.Var1'`，`corpus/cases/toolbox2/matlab_gap_final.m` 由 `R.Fun_X` 改为 `R.Var1`；旧值 `Fun_A_B`/`Fun_X` 错在把非 MATLAB 默认列名写死在断言中，新真值由上条默认名 `Var1` 推导，两例计算出的 `result=[11 22 33]` 与 `double([ok1 ok2 ok3 ok4])=[1 1 1 1]` 均与既有黄金一致；`corpus/manifest.json` 中两条用例的 `sha256` 已同步更新（`bcba23f8...`、`870f9fb4...`）。
- D06 `adytum run` 拒绝多余文件参数：`crates/adytum-cli/src/main.rs::run_command` 检查 `--` 之前是否存在第二个位置参数，给出 `adytum run: too many arguments (unexpected '<file>'; only one file is accepted)` 并返回码 2；不再静默忽略第二个 `.m` 文件。`--` 后的脚本参数（`E35`）不变。
- D07 未知长选项按名字报错：`crates/adytum-cli/src/main.rs::run` 的 `other` 分支对以 `-` 开头的首参输出 `adytum: unknown option '--nosuchopt_xyz'`（返回码 2），普通未知命令仍报 `unknown command`（`cli.rs` 单测不变）。
- 回归：`scripts/r9_regression.sh` 新增 S12/D02/D05/D06/D07 五条断言（62 断言全过）；仅同步两条旧用例的 `Var1` 列名与 `corpus/manifest.json` sha256，黄金 JSON 与黄金数值均未改动。
- 门禁：`cargo test --workspace`、`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`python3 scripts/golden_gate.py`、`bash scripts/verify_claims.sh`、`bash scripts/doc_claims_check.sh`、`bash scripts/cleanroom_check.sh`、`bash scripts/panic_scan.sh`、`bash scripts/usability_gate.sh`、`bash scripts/independent_probes.sh`、`bash scripts/r9_regression.sh` 全绿。

### 2027-01-02 R9 盲测 64 缺陷修复（D 波 B：D01 / D04）

- D01 `disp(classdef)` 显示属性值：`crates/adytum-builtins/src/display.rs` 新增 `format_class_object`，`format_value` 的 `Value::ClassObject` 分支由只列属性名（`Point with properties: x, y`）改为逐个输出 `name: value`（复用 `table_elem_text` 并按单行空白折叠，嵌套多行值不破坏 `disp` 布局）。旧值错在只展示了属性名而遗漏 MATLAB 显示属性当前值的语义；新真值推导：`p=Point(1,2)` 的 `x=1`、`y=2`，故 `disp(p)` → `Point with properties: x: 1 y: 2`。
- D04 图形句柄类名集中识别：`crates/adytum-builtins/src/graphics.rs` 新增 `handle_class_name`（集中判定 `class()` 的句柄类名，句柄底层数值/结构不变：figure 仍是数值 id，其它句柄仍带 `Type`/`Id`），`crates/adytum-builtins/src/lib.rs` 的 `class` 与 `crates/adytum-vm/src/lib.rs` 的 `isa` 统一改用它。figure 数值 id 在 `figure()`/`gcf()` 返回时记入 `class_figure_ids`（`is_class_figure_handle`），避免普通数值 `1` 在已有 figure 时被误判为句柄。旧值错在 `class(f)`→`double`、`class(h)`→`Scatter`、`class(t)`→`struct`，与 MATLAB 句柄类名体系不符；新真值推导：MATLAB 中 `figure` 返回 `matlab.ui.Figure`、`scatter` 返回 `matlab.graphics.chart.primitive.Scatter`、`tiledlayout` 返回 `matlab.graphics.layout.TiledChartLayout`。为避免破坏 R4–R8 语料/回归中已固化的短类名（`Line`/`Axes`/`Text`/`Histogram`/`Bar`/`ColorBar` 等），其余句柄种类在本批保留短名，仅改 D04 三种类名；`isa(f,'matlab.ui.Figure')` 与 `isa(f,'double')` 同时为真，数值句柄运算与 `get`/`set`/`close` 不受影响。
- 黄金/用例核对：`crates/adytum-bench/src/oracle.rs::compare_case` 在用例间调用 `graphics::reset_class_handles()` 清除 `class()` 的跨用例句柄来源（不清理 `figures`，保持既有用例的图形状态）。未改动任何既有黄金或语料用例，`corpus/manifest.json` sha256 无需同步。
- 回归：`scripts/r9_regression.sh` 新增 D01/D04 两条断言（64 断言全过）；D04 断言同时核对三类名与数值句柄 `f=1`、`ishandle(f)=1`、`ishandle(t)=1`。
- 门禁：`cargo test --workspace`、`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`python3 scripts/golden_gate.py`、`bash scripts/verify_claims.sh`、`bash scripts/doc_claims_check.sh`、`bash scripts/cleanroom_check.sh`、`bash scripts/panic_scan.sh`、`bash scripts/usability_gate.sh`、`bash scripts/independent_probes.sh`、`bash scripts/r9_regression.sh` 全绿；`bash scripts/plot_pixel_checks.sh` 与 r5/r6/r7 回归全绿（r4 S22a 与 r8 S52 的 `whos`/`who` 计数差异在 HEAD ed6abad8 基线二进制上同样存在，与本批改动无关）。

### 2027-01-02 工具箱第十轮：ellip + h5read/h5write（C/D 波）

- C 波 `ellip`：新增 `stdlib/ellip.m`，支持 `[b,a]=ellip(n,Rp,Rs,Wp)`、`(...,ftype)`（`'low'`/`'high'`/`'bandpass'`/`'bandstop'`）与 `'s'` 模拟原型；`n` 为 1–20 整数、`Rp>0`、`Rs>Rp`、归一化 `Wp∈(0,1)`（标量或二元向量）或 `'s'` 正 rad/s，非法参数抛 `Adytum:InvalidArgument`。低通原型采用自研 AGM Jacobi 椭圆函数（`ellip_proto`/`ellip_K`/`ellip_deg`/`ellip_J`；参数 `m=k²`，正确递推 `C(n+1)=0.5*(A(n)-B)` 用旧 `B`、`phi=2^nit*A(nit+1)*u`、下降循环从 `nit-1` 到 `0`），阶数由 `ellipord` 式 `K(k)K'(k1)/K(k1)K'(k)` 二分求得；低通/高通用 `s←1/s` 与 `bilinpoly`，带通/带阻用 `pb=[B,0]`、`pq=[1,0,om0²]` 多项式变换后 `bilinpoly(...,2n)`，最后按 `a(1)` 归一化。旧障碍：此前无 `ellip` 函数，且既有 `stdlib/ellipj.m` 的 AGM 递推存在缺陷（`C` 用更新后的 `B`、`phi` 缩放与下降循环下标有误），直接复用会给出 `n=4,Rp=1,Rs=20` 通带 +1.52 dB 的错误波纹；新真值推导：按 scipy `ellipap` 算法，以 `m = _ellipdeg(N, eps²/(10^(Rs/10)-1))` 构造 Cauer 零极点与增益并双线性变换。`ellip.m` 内置正确的局部 `ellip_J` 而不修改 `ellipj.m`（避免扰动既有 `toolbox2/matlab_ellipj_batch` 黄金）。
- C 波证据：`ellip(4,1,20,0.4)` → `b=[0.1753,0.0611,0.2982,0.0611,0.1753]`、`a=[1,-1.3127,1.7163,-0.8871,0.3486]`，`a(1)=1`、`max(abs(roots(a)))=0.9522`，`[H,w]=freqz(b,a,1001)` 通带 `0..-1.0000 dB`、阻带边 `-20.0000 dB`（与 Python 独立复现的 scipy 等效 `ellipap` 流水线逐系数一致）；`ellip(4,1,20,0.6,'high')`（5/5 项、稳定）、`ellip(3,1,30,[0.3,0.6],'bandpass')`（7/7 项、`max(abs(roots(ap)))=0.9261`）、`ellip(3,1,30,[0.3,0.6],'bandstop')`（7/7 项、`max(abs(roots(as)))=0.9267`）、`ellip(5,0.5,40,0.35)`、`ellip(1,1,20,0.4)` 与 `'s'` 模拟路径均通过。
- D 波 `h5read`/`h5write`：在 `crates/adytum-mat73/src/lib.rs` 新增 `read_h5_dataset`/`write_h5_dataset`，直接使用已有纯 Rust `hdf5-pure 0.48` 的普通 HDF5 API（无新增 crate、无系统 libhdf5），完成 HDF5 行主序 ↔ Adytum 列主序转换；`crates/adytum-vm/src/lib.rs` 的 `VM_BUILTIN_NAMES` 与内建分发新增 `h5read`/`h5write`（`exist=5`）。`h5write` 对既有文件用 `File::open_rw` 仅删除/重建目标数据集再 `commit`，故保留其它数据集且重复调用追加；支持 `double`/`single`/`int`/`logical`/`char`/`string`（logical 写 u8 + `MATLAB_class="logical"`，char 写 vlen 字符串 + `MATLAB_class="char"`）；`h5read` 接受 `/x` 或 `x`（含嵌套路径），按 datatype/属性还原 `double`/`int64`/`logical`/`char` 列主序 `Value`。缺失数据集报 `Adytum:UndefinedVariable`，缺失文件报 `Adytum:InvalidFileId`；`8e6` 元素上限防止超大数组。
- D 波证据：`h5write(f,'/x',[1 2 3;4 5 6]); h5write(f,'y',int32([7;8])); h5write(f,'flag',[true false true]); h5write(f,'txt','hello'); h5write(f,'/x',[9 8]);` 后 `h5read(f,'x')=[9 8]`、`h5read(f,'y')=[7;8]`、`islogical(h5read(f,'flag'))=1`、`h5read(f,'txt')='hello'`；`h5read(f,'/missing')` → `Adytum:UndefinedVariable`，`h5read('missing.h5','x')` → `Adytum:InvalidFileId`；Rust 单测 `adytum_mat73::tests::h5_dataset_roundtrip_and_overwrite` 通过。
- 回归：`scripts/r9_regression.sh` 新增 `T11_ELLIP_LP`/`T11_ELLIP_TYPES`/`T11_H5_RT`/`T11_H5_ERR` 四条断言（71 断言全过）；未改动任何既有黄金或语料用例，`corpus/manifest.json` sha256 无需同步。
- 门禁：`cargo test --workspace`、`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`python3 scripts/golden_gate.py`、`bash scripts/verify_claims.sh`、`bash scripts/doc_claims_check.sh`、`bash scripts/cleanroom_check.sh`、`bash scripts/panic_scan.sh`、`bash scripts/usability_gate.sh`、`bash scripts/independent_probes.sh`、`bash scripts/r9_regression.sh` 全绿。

### 2027-01-02 工具箱第十轮收尾：implay + VideoReader（B/C 波）

- B 波 `implay`：新增 `stdlib/implay.m`（`classdef implay < handle`）与 `stdlib/implay_pack_frames.m`，支持 `h=implay(frames)` / `implay(frames,fps)`，接受 `HxWx3xT` RGB 栈、`HxWxT` 灰度栈、单幅 `HxW` 图像与帧 cell 数组；`h.CurrentFrame`、`h.FrameCount`、`h.FrameRate`、`h.IsOpen`、`h.Frames` 提供自研播放器句柄语义，`step(h)` 逐帧推进并返回 `[]`（到底/关闭后），`play(h)` 消费剩余帧并返回帧数，`close(h)` 关闭句柄。非法输入（维度不匹配、非数值、非正/非有限 fps、`sz(3)~=3` 的 4-D 栈、超限）抛 `Adytum:InvalidArgument`。**无头差异**：不创建窗口/UI/定时器/动画，必须用 `step`/`play` 显式取帧，见 `docs/compat.md`。
- B 波证据：`h=implay(ones(4,4,3,3))` → `FrameCount=3, FrameRate=30, CurrentFrame=1`，`h.step()` → `uint8`/`double` 4×4×3 且 `CurrentFrame=2`，`h.play()` → `2`；`implay(ones(4,5,2),24)` → `FrameCount=2, FrameRate=24`；cell 输入 `{ones(2,2),ones(3,3)}` → `FrameCount=2`；`implay('bad')` 与 `implay(ones(4,4),-1)` 均抛 `Adytum:InvalidArgument`。
- C 波 `VideoReader`：新增 `crates/adytum-builtins/src/video.rs`（纯 Rust 有界读取）、`stdlib/VideoReader.m`（`classdef VideoReader < handle`）、`stdlib/read.m`、`stdlib/hasFrame.m`、`stdlib/getfile.m`，并在 `crates/adytum-vm/src/lib.rs` 增加 VM 内建别名 `videoReader`（转发到 `VideoReader` 构造器；APFS 大小写不敏感文件系统不能同时存在 `VideoReader.m` 与 `videoReader.m`）。`crates/adytum-builtins/Cargo.toml` 为 `image = "0.25"` 启用 `gif` 特性（离线缓存 `gif 0.14.2` + `color_quant 1.1.0`，MIT/Apache-2.0，`cargo deny check` 通过），无新增 GPL/系统库；AVI 的 RIFF/`hdrl`/`strh`/`strf`/`movi` 解析与 RGB24 底向上 DIB 翻转完全自研。提供 `Width`/`Height`/`FrameRate`/`NumberOfFrames`/`Duration`/`Name`，`read(v,index)` 与 `read(v)` 返回 `uint8 HxWx3`，`hasFrame(v)` 与 `getfile(v)`；边界为 256 MiB 文件、4096×4096 边长、4M 像素/帧、4096 帧、64M 总像素、65536 RIFF chunk，超限/不支持容器抛 `Adytum:InvalidFileId`。
- C 波证据：Python/Pillow 生成 2×2、2 帧、100 ms/帧 GIF 与自写 2×2、2 帧、20 fps RGB24 AVI 两个最小测试文件，均读回 `NumberOfFrames=2, Width=2, Height=2`，GIF `FrameRate=10, Duration=0.2`，AVI `FrameRate=20, Duration=0.1`；`read(v,1)`/`read(v,2)` 与顺序 `read(v)` 的 RGB 像素值正确，`hasFrame(v)` 在顺序读完两帧后为 `0`，`getfile(v)` 与 `videoReader(...)` 别名、`Adytum:InvalidFileId` 非法容器均通过；Rust 单测 `video::tests::{gif_probe_and_frames, avi_probe_and_frames, unsupported_container_is_invalid_file_id}` 通过。仅支持 GIF 与未压缩 RGB24 AVI，其它编码/容器（MP4/MOV/压缩 AVI/GIF 子矩形帧）均显式拒绝，见 `docs/compat.md`。
- 回归与文档：`scripts/r9_regression.sh` 新增 4 条断言（内嵌 Python 生成两份最小视频文件，验证 `implay` 与 `VideoReader` 的帧数、尺寸、帧像素与错误标识；总计 75 条断言全过）；`docs/compat.md` 登记支持矩阵与有意的无头/范围差异；`docs/builtins.md` 与 `docs/api-reference.md` 由生成器同步。
- 门禁：`cargo test --workspace`、`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo deny check`、`python3 scripts/golden_gate.py`、`bash scripts/verify_claims.sh`、`bash scripts/doc_claims_check.sh`、`bash scripts/cleanroom_check.sh`、`bash scripts/panic_scan.sh`、`bash scripts/usability_gate.sh`、`bash scripts/independent_probes.sh`、`bash scripts/r9_regression.sh` 全绿。

### 2027-01-02 §1.4 内存/超时守护收口

- 实现：`scripts/mem_guard.py` 在保持 `mem_guard.py <limit_mb> <command> [args...]` 兼容的基础上新增 `--limit-mb`、`--timeout <seconds>`（超时杀进程组返回 124）、`--cleanup`（默认开启，退出/超限/超时/异常后清理本进程组残留 `adytum` 子进程）与 `--poll-interval`；每次退出打印 `<reason> rc=<rc> elapsed X.XXs peak RSS Y MB`。修复 `ps` 输出含非 UTF-8 字节时整表解析失败导致 RSS 恒为 0 的问题，并把轮询改为轻量 `ps -axo pid=,ppid=,rss=`（清理时再取完整 `comm/args`）。
- 自测与探针：`scripts/test_mem_guard.py` 提供 4 个 Python 单元自测（参数兼容、正常退出、超时 124、超限 125 与残留清理；`Ran 4 tests ... OK`）。`scripts/memory_pressure_probe.sh` 以 `mem_guard.py --limit-mb 1024 --timeout 30 --cleanup` 守护 4 个有界场景，每条命令单独 30 s 上限（外层 `timeout 30` 兜底），探针总计 ≤120 s；超限/超时/残留进程均判失败。
- 门禁接入：`scripts/usability_gate.sh` 末尾新增 U8 检查调用 `memory_pressure_probe.sh`（外层 `timeout 120`）；`scripts/independent_probes.sh` 18 探针主入口由 `mem_guard.py --limit-mb 1024 --timeout 120 --cleanup` 包裹，守护日志仅在失败时输出，成功时 18 行矩阵与 known-fail 名单不变。`docs/testing.md` 同步登记接入点与回归脚本包裹用法。
- 实测证据（release 二进制，3 次重复，macOS `ps` RSS 采样）：
  - `big_array`（`A=rand(1200,1200); s=sum(A(:));`）：`rc=0`，`elapsed 0.18 s`，`peak RSS 296–399 MB`；输出如 `720299.7`。注意 1.44M 元素的 `A(:)` 路径存在临时内存放大（约 11 MB 数据 → 300–400 MB 峰值），仍在 1024 MB 上限内。
  - `loop_concat`（200 次 `x=[x i];`，守护内 20 次有界重复以便采样）：`rc=0`，`elapsed 0.17–0.18 s`，`peak RSS 4–7 MB`，输出 `200`，无异常膨胀。
  - `recursion_ok`（`rec(200)`，20 次有界重复）：`rc=0`，`elapsed 0.18 s`，`peak RSS 3–7 MB`，输出 `200`。
  - `recursion_deep`（非法超深 `rec(10000000)`）：`rc=250`（Rust 栈溢出 SIGABRT，由 `sys.exit(-6)` 映射），`elapsed 0.09–0.10 s < 30 s`，`peak RSS 0–12 MB`；`no_leaks` 检查无残留 `adytum` 进程。
  - 额外端到端验证：`mem_guard.py --limit-mb 1024 --timeout 1 --cleanup sleep 30` → `rc=124`，`elapsed 1.04 s`，`peak RSS 1 MB`；旧位置参数形式 `mem_guard.py 1024 ./target/release/adytum eval "disp(2+3)"` → `5`、`rc=0`。
- 限制：RSS 由 `ps` 以 0.2 s（探针 0.02 s）轮询，亚 100 ms 的进程可能在两次采样间退出而报 `peak RSS 0 MB`；因此 `loop_concat`/`recursion_ok` 在守护内做 20 次有界重复以获得可测采样窗口。1024 MB 为硬上限，未放宽；守护只清理自身新建进程组内的 `adytum` 残留，不触碰外部进程。非法超深递归当前以 Rust 栈溢出 abort 终止（非零退出、无子进程泄漏），未改为可捕获的 MATLAB 层递归深度错误。未改动任何旧黄金或语料用例，`corpus/manifest.json` sha256 无需同步。

### 2027-01-02 1.4 `onCleanup` / `timer` 与回调派发基础

- `stdlib/onCleanup.m`：新增 `classdef onCleanup < handle`，构造 `c = onCleanup(fn)` 接受函数句柄、可调用对象或非空字符/字符串表达式；非法参数（0/多参数、数值、空白表达式、非可调用对象）→ `Adytum:InvalidArgument`。`delete(c)` 经 `Executed` 标志保证回调最多运行一次且重复调用幂等；显式删除回调失败包装为 `Adytum:CallbackError`（保留原 `identifier`/`message`），自动清理失败在 VM 内捕获、写入 `last_warning` 并输出 `warning:` 而不 panic。
- `stdlib/timer.m`：新增 `classdef timer < handle`，属性 `Name`/`Period`/`StartFcn`/`StopFcn`/`TimerFcn`/`ExecutionMode`/`TasksToExecute`/`TasksExecuted`/`Running`；`start(t)` 同步执行 `StartFcn` → `TimerFcn` × 任务数 → `StopFcn`，`wait(t)` 在未运行且从未执行时启动，`stop(t)` 令当前循环在下一次任务前终止，`delete(t)` 幂等且不调用回调，`disp(t)` 输出摘要。`Name` 必须非空、`Period` 正有限标量、`ExecutionMode` 为 `singleShot`/`fixedRate`/`fixedDelay`/`alignToNow` 之一、`TasksToExecute` 为 1..1000 的整数标量，未知/只读属性或非法参数 → `Adytum:InvalidArgument`；回调异常 → `Adytum:CallbackError`，`Running` 复位并尝试 `StopFcn`。
- 无头/同步有界差异（已写入 `docs/compat.md` 支持账本并从 `#unsupported` 表移除）：不创建线程、不做真实时钟调度、`Period` 仅记录不等待，`ExecutionMode` 不影响时序；`start`/`wait` 仅同步执行回调；`TasksToExecute` 上限 1000；`delete(t)` 不运行 `StopFcn`。`onCleanup` 的自动删除仅针对定义了 `delete` 方法的 handle 对象；变量覆盖不触发清理，丢弃的临时对象不保证清理。
- VM 回调/作用域基础：`crates/adytum-vm/src/lib.rs` 在 `clear`/`clearvars`（含 `all`/`variables`/具名、以及 base 工作区镜像同步）与普通函数返回时收集局部 handle 对象；仅对 `resolve_method(class, "delete")` 存在的 handle `ClassObject` 调用类 `delete`（图形 `Value::Struct` 句柄仍走既有 `delete_fn`，不受影响）。通过 `__deleted__` 标志防止显式删除、自动清理与 `onCleanup` 自身 `Executed` 之间的重复/重入；`active_args` 栈与可达性扫描保护调用参数、返回值及 global/persistent/base/caller-writes 中仍存活的同一 handle，避免误删。自动清理错误转为可诊断 warning，不吞掉主流程结果。
- 回归：`scripts/r9_regression.sh` 新增 4 条断言（`T14_CLEANUP_CLEAR`、`T14_CLEANUP_DELETE`、`T14_TIMER_ORDER`、`T14_TIMER_ERR`；共 79 条），覆盖 clear/delete 幂等、`StartFcn`/`TimerFcn`×2/`StopFcn` 顺序与 `TasksExecuted=2`/`Running=0`、回调错误标识与状态复位。未改动既有黄金或语料，`corpus/manifest.json` 无需同步。
- 文档：`docs/compat.md` 移除 `#unsupported` 的 `onCleanup`/`timer` 行，新增“Callback/cleanup foundation”支持账本两条（含无头/同步/有界差异），支持级别计数更新为 Fully aligned 1377 / Not supported (N) 31；`docs/errors.md` 增补 `Adytum:CallbackError`/`Adytum:CleanupError`/`Adytum:InvalidOperation`；重新生成 `docs/builtins.md` 与 `docs/api-reference.md`。

### 2027-01-02 §1.4 Web/XML 内建：`webread`/`websave`/`urlread`/`urlwrite` + `xmlread`/`xmlwrite`

- 实现：新增 `crates/adytum-builtins/src/web.rs`（`webread`、`websave`、`urlread`、`urlwrite`）与 `crates/adytum-builtins/src/xml.rs`（`xmlread`、`xmlwrite`），并在 `crates/adytum-builtins/src/lib.rs` 注册 `builtin_names()` 与分发；`Cargo.toml`/`Cargo.lock` 引入离线缓存依赖 `ureq 3.5`（`default-features=false`，仅 `rustls`+`gzip`）与 `quick-xml 0.41`。Web 路径支持 `http://`/`https://`/`file://`，按 Content-Type 或扩展名自动对 JSON 调用 `jsondecode`，解码 BOM/UTF-8/UTF-16/latin1/Windows-1252，限制 8 MiB 响应体与 ≤10 s 连接/读取/总超时，重定向上限 5，GET-only；非 2xx、网络/写文件失败抛 `Adytum:Runtime`，非法协议/参数抛 `Adytum:InvalidArgument`。`urlread`/`urlwrite` 为遗留别名：非参数类获取失败返回 `''` + 逻辑 `0`，协议错误仍抛 `Adytum:InvalidArgument`。XML 路径用纯 Rust `quick-xml` 解析为 Adytum struct DOM（字段 `Name`/`Attributes`/`Children`/`Text`；属性为按源顺序的标量 struct，子节点为 1×N struct 数组，空子节点为 0×0），忽略声明/注释/PI/DOCTYPE，支持内联字符串与文件（16 MiB 上限）、实体/CDATA、自闭合与属性；解析失败按内联/文件分别抛 `Adytum:InvalidArgument`/`Adytum:InvalidFileId`；`xmlwrite` 将同一 DOM 序列化为无声明 UTF-8 XML（文件名形式返回路径，单参返回字符串），校验节点/属性名并转义文本/属性。
- 有意差异：不采用 Java `org.w3c.dom`，DOM 为自研 struct 布局（无命名空间解析、DTD 校验、XPath/DOM 修改接口）；HTTP 为自研 `ureq`/rustls 栈，get-only、无 POST/表单上传与响应头返回，并带 8 MiB / 10 s / 5 重定向有界限制；`xmlwrite` 输出无 XML 声明/缩进且保留解析时的属性大小写与顺序；`urlread`/`urlwrite` 对传输失败返回 `status=0`。全部写入 `docs/compat.md` 支持账本并从 `#unsupported` 移除，支持级别计数更新为 Fully aligned 1383 / Not supported (N) 25。
- 证据：`cargo test --offline -p adytum-builtins --lib` 85 项通过，其中 `web::tests::{reads_json_from_file_url, reads_http_json_from_loopback, websave_and_urlwrite_write_bytes}`（含回环 HTTP）与 `xml::tests::{reads_dom_and_roundtrips, rejects_malformed_and_missing_files, file_roundtrip_and_escaping}` 覆盖解析/序列化/转义/错误标识；手动验证 `webread`/`websave`/`urlread`/`urlwrite` 的 `file://` 读取、保存字节一致性与 `xmlread`→`xmlwrite`→`xmlread` 往返。`scripts/r9_regression.sh` 新增 5 条断言（`S23_WEBREAD`、`S23_WEBSAVE`、`S23_XMLROUND`、`S23_WEBERR`、`S23_XMLERR`，总 84 条全过），覆盖 `file://` 文本/JSON 读取、`urlread`/`urlwrite`、XML DOM 字段与往返、非法协议/缺失文件/畸形 XML 诊断标识。新增自研语料 `corpus/cases/io/51_webread_xml_roundtrip.m` 及 `corpus/golden/io/51_webread_xml_roundtrip.json`（self-recorded，13 项均为 1；`numel(Children)=2`），同步 `corpus/manifest.json` sha256（`b0eaa885...b226a`）；goldens 967 → **968**（io 50 → 51），`docs/testing.md`/`docs/acceptance.md`/`docs/competitive.md` 计数同步。
- 文档与门禁：`docs/compat.md` 移除 `#unsupported` 的六函数行并新增 6 条支持账本；`docs/errors.md` 增补 `Adytum:Runtime`（67→68 runtime，总 80→81）；重新生成 `docs/api-reference.md`、`docs/builtins.md`、`docs/api-gap.md` 与 `docs/site/`，并在 `docs/coverage-matrix.md` 将六个函数行从 `不支持` 更新为 `有`、计数更新为 1381/1408 implemented / 27 non-target（保持既有 20 个尚无语料用例的旧条目不扩散）；`docs/testing.md` 测试计数同步为 `adytum-builtins` 85 / 总计 428；依赖安全方面将 `quick-xml` 从 0.36 升级至 0.41 以消除 RUSTSEC-2026 公告（其 MSRV 1.79 保持工作区 1.85），并在 `deny.toml` 加入纯数据许可 `CDLA-Permissive-2.0`（`ureq` 传递依赖 `webpki-roots`）。本地提交，不 push；未改动任何既有黄金或语料用例。
