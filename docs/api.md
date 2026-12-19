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

## `adytum-syntax` (M1)

- `lex(source) -> LexResult { tokens, diagnostics }`
- `parse(source) -> ParseResult { program, diagnostics }`; `ast_ok()`
- `token`: `Span`, `Keyword`, `Op`, `NumberLit`, `TokenKind`, `Token`
- `ast`: `Program`, `Stmt`, `StmtKind`, `FunctionDef`, `Expr`, `ExprKind`
- `Diagnostic { offset, length, code, message }`; codes `A1xx` lexical,
  `A2xx` syntax
- CLI: `adytum parse <file.m> [--json]` emits `adytum.parse/v1`:
  `{schema, file, ast_ok, diagnostics:[{offset,length,code,message}]}`

## `adytum-bench` (M0)

- `SCHEMA = "adytum.bench/v1"`
- `SUITES`, `run_suite(&str) -> Result<String, AdytumError>`
- `ORACLE_SCHEMA = "adytum.oracle/v1"`, `oracle_report(suite, oracle, cases)`
- `CORPUS_SCHEMA = "adytum.corpus/v1"`, `validate_manifest`, `verify_manifest`,
  `sha256_hex`

## `adytum-cli`

- Binary `adytum`; exit codes `0` / `1` / `2` / `3`; see README.

## `adytum-linalg` (M4), `adytum-ir` (M2), `adytum-vm` (M2),
## `adytum-builtins` (M3)

Stub entry points only at M0; their public surfaces are designed when the
milestone opens.
