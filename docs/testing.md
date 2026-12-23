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

Track T suites: `core` (89), `builtins` (72), `linalg` (41), `program` (6),
`sparse` (12), `lang` (29), `toolbox` (24), `io` (17) run against GNU Octave
goldens; `table` (6) is a self-golden regression suite because GNU Octave has
no `table` class (`adytum oracle record --suite table`, oracle = adytum).

## Golden gate

`python3 scripts/golden_gate.py` (CI job `oracle`, before the suites) checks
that every corpus case has a golden and vice versa, that each golden's
`oracle` matches `corpus/oracle.json` (GNU Octave 11.3.0), that `case` paths
are repo-relative (`corpus/cases/...`), and that goldens match git HEAD.
Regenerating goldens (`scripts/generate_golden.py`) must be a separate
commit; pass `--allow-diff` only for local inspection.
