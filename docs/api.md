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

## `adytum-ir` (M2)

- `lower(&Program, unit_name) -> Unit`
- `Unit { name, kind: FileKind, main: FunctionCode, functions: Vec<FunctionCode> }`
- `FunctionCode { name, outputs, params, code: Vec<Insn>, is_function, globals, persistents }`
- `Insn` (stack machine): constants, load/store, `LoadOrEmpty`, `StoreTemp`/`LoadTemp`,
  `Bin(BinOp)`, `Colon3`, `Un(UnOp)`, short-circuit ops, `EndPush`/`EndVal`,
  `IndexRead`/`IndexWrite`, field ops, `Call`/`CallOrIndex`, handles,
  `BuildMatrix`, `CellExpand`, jumps, `LoopInit`/`LoopNext`, `TryPush`/`TryPop`,
  `Display`/`DisplayVar`, `Halt`
- `shift_anonymous(&mut Unit, offset)` for merging units into a session

## `adytum-vm` (M2)

- `run(source, unit_name) -> Result<RunResult { value, output }>`
- `eval(source) -> Result<Value, AdytumError>`
- `Session::new()`, `Session::eval(&mut self, source) -> Result<RunResult, _>`
  (persistent base workspace + function table for the REPL)
- Semantics: column-major indexing, linear/2-D indexing with `end`, logical
  masks, growth (`A(5)=x`, `A(3,4)=x`), deletion (`A(idx)=[]`), scalar
  broadcast, implicit expansion for elementwise ops, matrix `*`, transpose,
  `for` over columns, `while`, `if/elseif/else`, `switch/case/otherwise`,
  `try/catch` (MException struct), global/persistent declarations,
  anonymous handles with captured values, recursion limit 500

## `adytum-builtins` (M3 seed)

- `call(name, args, nout) -> Result<BuiltinResult { values, text }>`
- `is_builtin(name)`, `builtin_names()`
- `display::{Format, format_value, format_scalar}`
- Covered this round: constructors (`zeros ones eye linspace diag reshape
  repmat`), queries (`size numel length ndims isempty isscalar isvector isrow
  iscolumn class isnumeric isreal islogical ischar iscell isstruct isequal`),
  math (`abs sqrt exp log log2 log10 floor ceil round fix sign real imag conj
  angle complex sin cos tan mod rem`), reductions (`sum prod cumsum min max
  mean find`), strings (`disp fprintf sprintf num2str int2str`), casts
  (`double single logical char int8..uint64`), misc (`error deal pi true false
  Inf NaN eps`); full table in `docs/builtins.md`

## `adytum-linalg` (M4)

Stub entry point only; matrix division and decompositions land in M4.

## `adytum-linalg` (M4)

Value-level entry points (`adytum_core::Value` in, `Value` out; complex
results stay `Complex`, real results collapse to `Double`):

- `mldivide`, `mrdivide` (`\`, `/`): square LU solve, tall QR least
  squares, underdetermined minimum-norm via `pinv`; `solve(&NumericArray,
  &NumericArray)` wrapper kept for the bench.
- `inv`, `det`, `rank`, `trace`, `norm` (`2`, `1`, `inf`, `'fro'`), `cond`,
  `pinv`, `null_space`, `orth`, `kron`, `matrix_power`.
- Multi-output: `lu(a, nout)` (1: packed, 2: `L*U==A` form, 3: `L,U,P`),
  `qr(a, nout)` (`Q,R`), `chol(a)` (upper `R`), `eig(a, nout)`
  (Hermitian Jacobi / Hessenberg + shifted QR + inverse iteration),
  `svd(a, nout)` (one-sided Jacobi; `U,S,V`).
- Internal `Mat` is dense complex column-major; algorithms operate on
  `Complex` with `f64` tolerances (`eps * max(m,n) * scale`).

## Track T oracle runner (`adytum-bench::oracle`, CLI `adytum oracle run`)

- `run_oracle_suite(corpus_dir, suite) -> Vec<CaseOutcome>` compares each
  `corpus/cases/<suite>/*.m` (script assigning `result`) against
  `corpus/golden/<suite>/*.json` on class, size, value (rel/abs 1e-12, NaN
  equal), and error identifier (`Adytum:*`).
- `dump_value(&Value)` emits the canonical Track T JSON dump
  (`numeric`/`complex`/`logical`/`char`/`cell`/`struct`).
- `adytum oracle run --suite <core|builtins|linalg> [--json] [--corpus DIR]`
  emits `adytum.oracle/v1`; exit 0 only when every case matches.
- Goldens are produced locally by `scripts/generate_golden.py` driving
  `adytum oracle record --suite <suite>` (self-developed corpus,
  `corpus/oracle.json`); no external oracle or third-party corpus is used.

## `adytum-ir` optimisation pass (M5)

- `opt::fold_code(&mut Vec<Insn>)`, `opt::fold_unit(&mut Unit)`: peephole
  constant folding over straight-line real-double constants
  (`Const a Const b Bin(op)` for `+ - * /` and element-wise aliases,
  `Const a Un(Neg)`, and `Const Pop` removal), iterated to a fixpoint with
  full branch-target remapping. `lower()` runs it on every compiled unit;
  semantics stay identical to the unfolded VM reference (tests compare).

## `adytum-jit` (M5)

- `compile(&FunctionCode, out_var) -> Result<JitResult, AdytumError>`:
  `JitResult::Compiled(JitFunction)` for straight-line scalar bodies
  (≤4 `f64` parameters, ≤64 variables, `Const/Load/Store/Bin + - * / /
  Un Neg / Pop / Halt`, no globals/persistents, loads must refer to
  parameters or earlier stores), else `NotEligible(reason)`.
- `JitFunction::run_with(&[f64]) -> Option<f64>`, `nparams()`; `run()` for
  zero-argument functions.
- VM integration: `call_user` counts calls per function name; from the 3rd
  call an eligible single-output function with scalar `f64` arguments runs
  the compiled code directly (VM remains the fallback and reference).
  `Session::jit_compiled_count()` reports compiled functions for tests.

## Copy-on-write buffers (`adytum-core`, M5)

- Every array type (`NumericArray`, `ComplexArray`, `SingleArray`,
  `IntArray`, `LogicalArray`, `CharArray`, `CellArray`, `StructArray`)
  stores its column-major buffer as `Arc<Vec<T>>`.
- Cloning a `Value` (assignment, argument passing, anonymous-function
  capture, REPL workspace snapshots) now shares the buffer; any mutation
  (`data_mut`, `set`, struct field growth) goes through `Arc::make_mut`,
  giving value semantics with copy-on-write.
- `crates/adytum-core` test `copy_on_write_isolates_clones` covers array,
  `Value` and struct-field cases.

## `adytum-mat` (M6)

- `write_bytes(&[(String, Value)]) -> Vec<u8>`, `read_bytes(&[u8]) -> Result<Vec<(String, Value)>, _>`,
  `write_mat(path, &vars)`, `read_mat(path)`: MAT Level 5 v5/v6 uncompressed.
- CLI: `adytum mat ls <file.mat>` lists variables (size, class, bytes, name).
- VM builtins: `save`, `load`, `clear`, `whos` (via `call_vm_builtin`).

## C ABI (`adytum-capi` → `libadytum`)

Header: `include/adytum.h`; smoke: `examples/capi/smoke.c` (`make capi-smoke`).

- `AdytumSession *adytum_session_new(void)` / `void adytum_session_free(AdytumSession *)`
- `int adytum_session_eval(AdytumSession *, const char *code, char **out_text)`
  → 0 ok (console output in `*out_text`), 1 runtime/syntax error (message in
  `*out_text`), 2 null argument; release `*out_text` with `adytum_string_free`.
- `size_t adytum_session_workspace_len(const AdytumSession *)`
- `int adytum_session_set(AdytumSession *, const char *name, const char *code)`
  → 0 ok (defines `name` by evaluating `code`, e.g. `"y = x + 1"`),
  1 code error or `name` not defined, 2 null argument.
- `int adytum_session_delete(AdytumSession *, const char *name)` → 0 variable
  existed and was removed, 1 it did not exist, 2 null argument.
- `char *adytum_session_list(AdytumSession *)` → newline-separated sorted
  workspace variable names (release with `adytum_string_free`); null on null
  arguments.
- `void adytum_session_clear(AdytumSession *)` → remove all workspace variables.
- `const char *adytum_version(void)`
- `void adytum_string_free(char *)`
- Crate types: `cdylib` (`libadytum.so`/`.dylib`/`.dll`), `staticlib`
  (`libadytum.a`) and `rlib`; `ADYTUM_ABI_VERSION` in the header mirrors
  `adytum_abi_version()`.
- ADR 0010 documents the FFI/`unsafe` boundary; `adytum-capi` and
  `adytum-jit` are the only crates not under `unsafe_code = "forbid"`.

## `adytum-mat73` (M6+, HDF5)

- `read_mat73(path) -> Result<Vec<(String, Value)>, AdytumError>` and
  `write_mat73(path, vars)`: MAT v7.3 read/write built on pure-Rust
  `hdf5-pure` (no C library).
- Bridges values through `serde_json::Value`; supports numeric/complex
  matrices, char, struct, cell and table columns. Struct field order is
  preserved (`serde_json` `preserve_order`).
- `load(file)` auto-detects v7.3 by the HDF5 signature (offset 0 or 512 in
  the MATLAB userblock); `save(file, ..., '-v7.3')` writes it.

## `adytum-mlx` (M6+)

- `read_mlx(path) -> Result<String, AdytumError>` extracts embedded `.m`
  code from `matlab/document.xml`.
- `write_mlx(path, code)` writes a minimal OPC package.
- `extract_code(xml)` is the pure text extractor (runs → paragraph lines).
- CLI: `adytum mlx extract <file.mlx> [out.m]`,
  `adytum mlx pack <in.m> <out.mlx>`; `adytum run file.mlx` runs the code.

## `adytum-wasm` (M6+)

- `Repl::new()`, `Repl::eval(code) -> String` (console output or error text),
  `Repl::workspace_size()`; on wasm32 exported to JS as `WasmRepl` via
  `wasm-bindgen` (checked in `examples/wasm/index.html` usage).
