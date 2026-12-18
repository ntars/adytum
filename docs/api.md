# Public API

This file tracks the stable public surface of each crate. APIs marked
**frozen** may only be extended additively.

## `adytum-core` (M0 — provisional, frozen at M2)

### `Dims`

- `Dims::new(Vec<usize>) -> Dims` — at least two dimensions; trailing `1`s
  trimmed; empty input becomes `1x1`.
- `Dims::matrix(rows, cols)`, `Dims::scalar()`, `Dims::empty()`
- `as_slice() -> &[usize]`, `ndims()`, `rows()`, `cols()`, `numel()`,
  `is_scalar()`, `matches(&Dims) -> bool`

### `NumericArray`

- `NumericArray::zeros(Dims)`, `from_column_major(Dims, Vec<f64>)`
- `dims()`, `numel()`, `all_finite()`, `data()`, `get_linear(usize)`,
  `get(row, col)`

### `Value`

- `Value::Double(NumericArray)`
- `class_name() -> &'static str`
- `dims() -> &Dims`

### `AdytumError`

- `Unimplemented { feature, milestone }`, `Syntax { offset, message }`,
  `Runtime { id, message }`, `Io { message }`
- `kind() -> &'static str` — `"unimplemented" | "syntax" | "runtime" | "io"`

## `adytum-syntax` (M1 — planned)

- `lex(source) -> Vec<Token>`
- `parse(source) -> ParseResult` with CST/AST, spans and diagnostics
- `adytum.parse/v1` JSON schema (see `docs/architecture.md`)

## `adytum-bench` (M0)

- `SCHEMA = "adytum.bench/v1"`
- `SUITES`, `run_suite(&str) -> Result<String, AdytumError>`
- `ORACLE_SCHEMA = "adytum.oracle/v1"` (field contract fixed in M0)

## `adytum-cli`

- Binary `adytum`; exit codes `0` / `1` / `2` / `3`; see README.

## `adytum-linalg` (M4), `adytum-ir` (M2), `adytum-vm` (M2),
## `adytum-builtins` (M3)

Stub entry points only at M0; their public surfaces are designed when the
milestone opens.
