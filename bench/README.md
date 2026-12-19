# Adytum Benchmarks

Every capability ships with a machine-readable score. Reports use the
one-line JSON schema `adytum.bench/v1`.

```sh
adytum bench --suite smoke --json
# or
cargo run -q -p adytum-cli -- bench --suite smoke --json
```

## Report fields

| Field | Meaning |
|---|---|
| `schema` | `adytum.bench/v1` |
| `suite` | Suite name (`smoke` at M0) |
| `tool` | `{ name, version }` of the binary producing the report |
| `machine` | `{ arch, os, family, cpus }` |
| `metrics` | `cases_total`, `cases_passed`, `pass_rate`, `duration_ms` |
| `cases` | Per-case `{ name, passed, duration_ms }` |

## Record

### 2026-12-19 — M0 skeleton

- Host: macOS (aarch64), 18 logical CPUs
- Tool: `adytum 1.0.0-alpha.1`
- Command: `adytum bench --suite smoke --json`

| Metric | Value |
|---|---|
| `cases_total` | 6 |
| `cases_passed` | 6 |
| `pass_rate` | 1.000 |
| `duration_ms` | ~0.11 (debug build; varies run to run) |

Cases: `core.scalar_dims`, `core.zeros_numel`, `core.column_major`,
`syntax.parse_function`, `vm.eval_stub_m2`, `linalg.solve_stub_m4`.

Record 2 (2026-12-19, after M1 syntax landing): `syntax.parse_stub_m1` was
replaced by `syntax.parse_function` verifying `adytum-syntax::parse` on a
function file; pass rate 1.000, `duration_ms` ~0.11 (debug, varies run to run).

Regression rule: a milestone's suite must not regress more than 10% against
this record (bench gate) and pass rates follow the milestone gates in the
checklist.

## Suite roadmap

| Suite | Delivered | Content |
|---|---|---|
| `smoke` | M0 | Skeleton contract: core dims/array, syntax/vm/linalg stubs |
| `perf` | M5 | Scalar loop 1e7, `A(i)=A(i)+1`, Fibonacci recursion, 1000×1000 matmul, `sum`, string concat |
