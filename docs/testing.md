# Testing Overview

`cargo test --workspace` is the single gate; `make ci` adds fmt, clippy
`-D warnings`, cargo-deny, the bench smoke suite and the C ABI smoke.

| Crate | Tests and evidence |
|---|---|
| `adytum-core` | unit tests for Dims/arrays/complex/sparse/table/tables; COW isolation |
| `adytum-syntax` | lexer/parser unit tests; corpus gate (valid + error cases); golden AST snapshots; deterministic fuzz smoke |
| `adytum-ir` | lowering unit tests; constant folding and dead-code elimination tests |
| `adytum-vm` | 40+ unit tests (values, indexing, classes, access modifiers, closures, nested functions, arguments, save/load, tables, containers.Map, subsref/subsasgn, horzcat overload) + property tests (`tests/props.rs`) |
| `adytum-builtins` | unit tests for display formatting and the builtin table |
| `adytum-linalg` | LU/QR/Cholesky/SVD/eig/rank/pinv/norm/kron unit tests |
| `adytum-jit` | straight-line, parameters, while loop, IEEE division, 120 generated consistency programs |
| `adytum-mat` | v5/v6 roundtrips (numeric/logical/char/int/cell/struct), compressed read/write, big-endian fixture, sparse, bad files |
| `adytum-mat73` | JSON bridge roundtrips, struct field order, file roundtrip |
| `adytum-mlx` | code extraction, XML entity roundtrip, `.mlx` file roundtrip |
| `adytum-wasm` | native REPL test (eval/state/errors/string output); wasm32 build in CI |
| `adytum-capi` | C ABI roundtrip and error path unit tests + `examples/capi/smoke.c` |
| `adytum-bench` | smoke/perf suite self-tests, manifest validation, oracle report schema |
| `adytum-cli` | CLI contract tests (version/help/exit codes/eval/run/repl/parse/oracle/mlx) |

Track T suites (self-developed corpus): `core` (89), `builtins` (201),
`linalg` (48), `program` (6), `sparse` (27), `lang` (39), `toolbox` (97),
`io` (50), `table` (21), `formats` (15), `plot` (28), `gpu` (6), `toolbox2` (340) — all cases and goldens are authored/recorded in this
repository (`adytum oracle record --suite <suite>`, oracle = adytum).

## Oracle report fields (A-40)

`adytum oracle run --suite <name> --json` emits one-line `adytum.oracle/v1`:

- top level: `schema`, `suite`, `oracle { name, version, app, build }`,
  `cases_total`, `cases_passed`, `cases[]`
- per case: `name`, `case_id` (`<suite>/<name>`), `verdict` (`pass`/`fail`),
  `passed`, `diff_kind`, `detail`, `metrics` (ordered name→number, e.g.
  `{"passed":1.0}`), `tolerance` (`1e-12`), `oracle { app, version, build }`

The parser snapshots `corpus/syntax` (26) and `corpus/syntax-errors` (7) are
covered by `adytum-syntax` unit tests (option B), not by the oracle runner:
`adytum oracle run --suite syntax` exits 2 with the available suite list,
and that list includes `formats`.

## Golden gate

`python3 scripts/golden_gate.py` (CI job `oracle`, before the suites) checks
that every corpus case has a golden and vice versa, that each golden's
`oracle` matches `corpus/oracle.json` (self-developed `adytum 1.0.0`), that `case` paths
are repo-relative (`corpus/cases/...`), and that goldens match git HEAD.
Regenerating goldens (`scripts/generate_golden.py`) must be a separate
commit; pass `--allow-diff` only for local inspection.

## Blind-test regression scripts

`bash scripts/r4_regression.sh` (85), `bash scripts/r5_regression.sh` (97),
`bash scripts/r6_regression.sh` (87) and `bash scripts/r7_regression.sh` (68)
are rerunnable semantic regression scripts over the release CLI (R7 covers
S01–S35, E01–E25 and D01–D05).

## Claim and provenance gates

- `bash scripts/cleanroom_check.sh` (CI job `cleanroom`, `make cleanroom`):
  no copyleft or vendor copyright headers in first-party source, no external
  oracle cited as a golden source, no-affiliation notice present,
  `deny.toml` allowlist rejects copyleft, required provenance files exist.
- `bash scripts/verify_claims.sh` (same job): README/document numbers must
  match the repository and the built CLI (workspace version, crate count,
  smoke `cases_total`, golden count and per-suite sums), and outdated
  "not enforced" wording is rejected. It skips the CLI-dependent checks
  when no binary is built, so it also runs before `cargo build`.

## Test count snapshot (2026-12-28)

`grep -rc '#\[test\]' crates/<crate> --include=*.rs | awk -F: '{s+=$2} END{print s}'`
per crate (checked by `python3 scripts/test_counts.py`):

| Crate | `#[test]` count |
|---|---|
| `adytum-bench` | 10 |
| `adytum-builtins` | 79 |
| `adytum-capi` | 3 |
| `adytum-cli` | 49 |
| `adytum-core` | 23 |
| `adytum-ffi` | 1 |
| `adytum-formats` | 9 |
| `adytum-ir` | 10 |
| `adytum-jit` | 26 |
| `adytum-linalg` | 30 |
| `adytum-lsp` | 2 |
| `adytum-mat` | 8 |
| `adytum-mat73` | 8 |
| `adytum-mlx` | 3 |
| `adytum-syntax` | 36 |
| `adytum-vm` | 123 |
| `adytum-wasm` | 2 |

Total `#[test]`: **418** across 17 crates.

The Track T golden suite adds 967 corpus cases across 12 suites (above).

### Syntax suite (no goldens)

`adytum oracle run --suite syntax` checks `corpus/syntax` (25 files, must
parse with zero diagnostics) and `corpus/syntax-errors` (7 files, must produce
at least one diagnostic) — 32 cases, all passing; `--suite syntax-errors`
checks only the 7 error files. This suite is counted separately from the 12
golden suites.


## Formats suite (2026-12-27)

`adytum oracle run --suite formats --json` runs `adytum formats inspect` on
the self-authored samples under `corpus/formats/<fmt>/` and compares the JSON
to `corpus/golden/formats/<fmt>/<stem>.json`: `slx`, `mlx`, `fig`, `p`
(6/6). Unknown containers fail with `Adytum:FormatError`.

## Fuzz, SBOM and reproducible builds (MB-09)

- Nightly fuzz workflow `.github/workflows/fuzz-nightly.yml`: in-process fuzz
  examples for lexer/parser (`adytum-syntax --example fuzz`), lowering/VM
  (`adytum-vm --example vm_fuzz`) and MAT parsing (`adytum-mat --example
  mat_fuzz`), plus the self-contained `scripts/fuzz_smoke.py` (parser / eval /
  formats random inputs).
- `python3 scripts/sbom.py --out sbom.json` emits a CycloneDX-style SBOM from
  `Cargo.lock` (116 components in the current lock).
- `bash scripts/reproducible.sh --out docs/reproducible.md` builds the release
  CLI twice (`--locked`, fixed `rust-toolchain.toml`) and compares sha256
  (identical: `d7fd57d2...`).

## Line coverage baseline (MB-09, 2026-12-28)

`bash scripts/coverage.sh --floor 50` builds `adytum-syntax` with
`-C instrument-coverage`, runs its tests, and reports line coverage with the
toolchain's `llvm-profdata`/`llvm-cov`:

- adytum-syntax line coverage: **65.79%** (floor 50%; includes test files)
- adytum-core line coverage: **72.48%** (same method; `COVERAGE_CRATE=adytum-core`)

`COVERAGE_CRATE=<crate>` selects the crate to instrument (default
`adytum-syntax`). The script exits non-zero when coverage falls below `--floor`.

## Fuzz smoke (2026-12-28)

`python3 scripts/fuzz_smoke.py --iters 60 --seed 1 --bin target/debug/adytum`
runs 3 modes per iteration (parse/eval on mutated inputs, formats inspect on
random bytes): **180 runs, 0 crashes** (~1.1 s). The nightly workflow
`fuzz-nightly.yml` runs the same script with 200 iterations (`cli-fuzz-smoke`
job) plus the lexer/parser, lowering/VM, MAT and MLX fuzzers.

## CI platform matrix

Main CI (`.github/workflows/ci.yml`) runs tests and release builds on
`ubuntu-latest` and `windows-latest` plus fmt/clippy/deny/wasm32/bench/golden/
capi jobs. macOS test + release build live in `.github/workflows/macos-ci.yml`
(weekly schedule and `workflow_dispatch`)
because the hosted macOS runner queue is slow and was blocking main CI;
macOS is covered locally by `make ci` and `scripts/usability_gate.sh`.

## Developer make targets

- `make ci` — fmt-check, clippy, test, deny, cleanroom (golden + claims), bench smoke, C ABI smoke
- `make coverage` — line coverage baseline (`scripts/coverage.sh --floor 50`)
- `make jit-consistency` — default vs `ADYTUM_JIT=0` verdicts (`scripts/jit_consistency.sh`)
- `make release-check` — `scripts/release_check.sh --all`


## Coverage (MB2-09, 2026-12-29)

`cargo llvm-cov --workspace --summary-only` → TOTAL regions **69.72%**,
functions **71.75%**, lines **70.49%** (line gate `--fail-under-lines 70`).

| File | Lines |
|---|---|
| `adytum-syntax/src/lexer.rs` | 98.00% |
| `adytum-syntax/src/parser.rs` | 94.86% |
| `adytum-ir/src/lower.rs` | 92.72% |
| `adytum-jit/src/lib.rs` | 89.80% |
| `adytum-jit/src/arrays.rs` | 70.25% |
| `adytum-formats/src/lib.rs` | 74.92% |
| `adytum-vm/src/lib.rs` | 61.42% |
| `adytum-builtins/src/lib.rs` | 71.54% |
| `adytum-builtins/src/extra.rs` | 47.07% |
| `adytum-builtins/src/graphics.rs` | 82.38% |
| `adytum-builtins/src/strings.rs` | 48.33% |
| `adytum-builtins/src/xlsx.rs` | 59.34% |
| `adytum-cli/src/main.rs` | 68.85% |
| `adytum-bench/src/lib.rs` | 59.51% |
| `adytum-bench/src/oracle.rs` | 49.05% |
| `adytum-linalg/src/decomp.rs` | 82.05% |
| `adytum-mat/src/lib.rs` | 81.08% |
| `adytum-lsp/src/lib.rs` | 84.74% |

## Fuzzing (MB2-09)

- `cargo fuzz list` → `parser`, `vm`, `formats` (in `fuzz/`).
- Local short runs (nightly toolchain): parser **353017 runs / 11 s**,
  vm **37087 runs / 9 s**, formats **361727 runs / 9 s** — **0 crashes**.
- `.github/workflows/fuzz-nightly.yml` runs each target 30 min (cargo-fuzz
  matrix job).
- Corpus artifacts are gitignored (`fuzz/corpus`, `fuzz/artifacts`).

## 独立探针与门禁的关系（RT-11b/11c）

- `scripts/independent_probes.sh`（18 组探针，清单 `scripts/probe_manifest.txt` P01–P18）直接驱动 release 二进制做外部行为检查，不读取自评报告；`--report` 只打印矩阵，`--ci` 启用 known-fail 棘轮（`scripts/probes_known_fail.txt`）。
- `scripts/usability_gate.sh` 包含标准 MATLAB 语法检查（`check_std`），失败项由 `scripts/gate_known_fail.txt`（`gate:<id>` 前缀）登记；列了但通过 → 判失败（过期条目）。
- `make ci` 包含 `probes` 与 `usability_gate`；`.github/workflows/ci.yml` 有独立 `probes` 步骤（`bash scripts/independent_probes.sh --ci`，不得带 `if:`/`continue-on-error`），由 `scripts/verify_claims.sh` 断言防回潮。
- 黄金来源与解析真值：`corpus/analytic_required.txt`、`corpus/analytic_policy.json` 由 `scripts/golden_gate.py` 校验并打印各套件 analytic 比例（RT-11a）。

## 内存/超时守护与压力探针（§1.4）

- `scripts/mem_guard.py` 保持旧调用 `python3 scripts/mem_guard.py <limit_mb> <command> [args...]`，并支持 `--limit-mb <mb>`、`--timeout <seconds>`、`--cleanup`（默认开启）、`--poll-interval <seconds>`。0.2 s 轮询整棵进程子树 RSS；超 1024 MB 杀进程组返回 125，超时杀进程组返回 124，退出时（含超限/超时/异常）清理本进程组残留 `adytum` 子进程，并打印实际耗时与峰值 RSS。
- `scripts/test_mem_guard.py` 提供 4 个 Python 单元自测（参数兼容、正常退出、超时 124、超限 125 与残留清理），`python3 scripts/test_mem_guard.py` 运行，不影响 `golden_gate.py`。
- `scripts/memory_pressure_probe.sh` 用 `mem_guard.py --limit-mb 1024 --timeout 30` 守护 4 个有界场景（大数组、200 次拼接、k=200 递归、非法超深递归），每条命令单独 30 s 上限、总计 ≤120 s；每类打印峰值 RSS 与耗时，超限/超时或残留进程即失败。
- 门禁接入点：`scripts/usability_gate.sh` 末尾的 U8 检查调用 `memory_pressure_probe.sh`（`timeout 120` 外层兜底）；`independent_probes.sh` 的 18 探针主入口由 `mem_guard.py --limit-mb 1024 --timeout 120 --cleanup` 包裹，守护日志仅在失败时输出，成功时的 18 行矩阵与 known-fail 棘轮输出不变。所有回归脚本同样可用 `python3 scripts/mem_guard.py --limit-mb 1024 --timeout <N> --cleanup bash scripts/rN_regression.sh` 包裹。


## JIT 覆盖矩阵（RT-08b）

函数级 JIT 在函数被调用第 3 次后尝试编译；`ADYTUM_JIT=0` 强制 VM 解释路径；不支持的指令返回 `NotEligible` 并由 VM 执行（不产生半执行副作用）。

| 类别 | 标量 JIT（`compile`） | 数组 JIT（`compile_arrays`） |
|---|---|---|
| 参数 | f64 标量，最多 4 个 | 标量 + Double 数组参数（≤2 维，索引/`end` 识别为数组变量） |
| 输出 | 单输出与多输出（`[a,b]=f(...)` 每输出独立编译，最多 8 输出） | 数组输出或标量输出（标量槽） |
| 算术 | `+ - * /`、比较、`&& ||`、一元 `- + ~` | 同上（标量运算）+ 数组单索引读写 |
| 循环 | 标量范围 `for`（`a:b`/`a:step:b`）、`while`、分支 | 标量范围 `for`、分支 |
| 内建 | 标量数学/取整/`sum/prod/mean/min/max/numel/length` 等（`scalar_builtin_eligible`） | `numel`/`length` 与标量内建；数组逐元素表达式（如 `sum(a.*b)`）当前 deopt 回 VM |
| 回退 | 未支持指令/非标量实参→`NotEligible`，VM 解释 | 非 double/越界/非 2 维数组→deopt 回 VM |
| 一致性 | `scripts/jit_consistency.sh` 比较 perf/oracle 判定与 jit 语料 stdout 字节 | 同左 |

## 完成定义 v2（RT-11d）

一个函数/特性算「完成」必须**同时**满足下列五条（缺一不算完成）：

1. **标准 MATLAB 语法行为用例过**——用标准写法（不是 Adytum 方言）运行并对结果断言；
2. **黄金 `source.analytic`**——有闭式/构造真值的用例必须标 `analytic`，在 `corpus/analytic_required.txt` 中不得为 `self-recorded`；`self-recorded` 必须有 ≥8 字符理由且不在 required 列表；套件 analytic 比例不得低于 `corpus/analytic_policy.json` 棘轮；
3. **红探针可反向打红**——把实现改错（或删掉关键分支）时对应测试/探针必须失败，恢复后转绿；
4. **用户路径性能**（如涉及）——以 `adytum run`/`eval` 的真实路径计时为准，不以 `eval_capture` 等整脚本快捷路径代替；
5. **文档 / `compat.md` 状态同步**——`docs/compat.md` 差异与限制、`docs/acceptance.md` 证据、`CHANGELOG.md` 同步。

**`exist>0` 不再算完成**：函数只要「存在」（`exist` 返回非 0）不能作为完成判据——必须通过上述 1–5 条。旧 MB2 卡以 `exist=0` 抽样 / 自录黄金判完成的自评一律作废（见 `docs/acceptance.md` 的「2026-12-30 独立复核」小节）。
