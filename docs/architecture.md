# Adytum Architecture

Status: living document, first version at M0 (2026-12-19).

## 1. Goal

One repository, one binary, one MIT-licensed runtime that reads `.m`, evaluates
it with semantics aligned to MATLAB's observable behavior (black-box behavior
alignment — not a clone or reverse-engineering of MATLAB), and reports
machine-checkable results.

Pipeline:

```
.m source ──lex/parse──▶ AST/CST ──lower──▶ bytecode ──VM──▶ Value ──display──▶ text
                                                         │
                                                         └─ (M5) JIT fast path
```

No MATLAB license, no GPL code, no cloud, no Python.

## 2. Forms

| Form | What it is | Consumer |
|---|---|---|
| Library | `adytum-*` Rust crates, later a C ABI | hosts embedding `.m` evaluation |
| CLI | single binary `adytum`, multiple subcommands | developers, CI, scripts |
| REPL | `adytum repl` | exploration, teaching |

## 3. Workspace crates (17 as of 2026-12-28)

| Crate | Responsibility | Delivery |
|---|---|---|
| `adytum-core` | Value model: `Dims`, numeric/logical/char/cell/struct/string/table/sparse/class objects, function handles; `AdytumError`; class precedence | M0 start, frozen in M2 (additive since) |
| `adytum-syntax` | Lexer + parser + AST + spans + diagnostic recovery | M1 |
| `adytum-ir` | Scope analysis, lowering, bytecode, constant-folding pass | M2 |
| `adytum-vm` | Frames, indexing/assignment, cs-lists, try/catch, global/persistent, path and package resolution, class runtime, `Session` REPL state, MAT/MLX save-load | M2 onward |
| `adytum-builtins` | Builtin function table, string class functions, display formatting | M3 onward |
| `adytum-linalg` | Dense LU/QR/Cholesky/SVD/eig and operator kernels | M4 |
| `adytum-jit` | Cranelift JIT fast path for scalar bodies: straight-line, branches, while, for-range loops (host targets). Disable with `ADYTUM_JIT=0` or CLI `--jit off`; `jit_enabled()` gates both eval_capture and function-call JIT | M5 |
| `adytum-mat` | MAT Level 5 v5/v6 read/write, `miCOMPRESSED` read/write | M6 |
| `adytum-mat73` | MAT v7.3 (HDF5) read/write via pure-Rust `hdf5-pure` | M6+ |
| `adytum-mlx` | Minimal `.mlx` OPC zip code extraction/packing | M6+ |
| `adytum-ffi` | Dynamic library loading and C calls (`loadlibrary`/`calllib`/`libisloaded`/`unloadlibrary`, host-only) | M6+ |
| `adytum-lsp` | Minimal Language Server Protocol (JSON-RPC over stdio: diagnostics/completion) | M6+ |
| `adytum-formats` | File-format inspection: `.slx`/`.mlx`/`.fig`/`.p`/MAT container identify + structure JSON | M6+ |
| `adytum-wasm` | Browser REPL bindings (`WasmRepl`) for `wasm32-unknown-unknown` | M6+ |
| `adytum-capi` | `libadytum` cdylib + `include/adytum.h` C ABI | M6+ |
| `adytum-bench` | `adytum.bench/v1` harness, `adytum.oracle/v1` Track T runner, corpus manifest | M0 onward |
| `adytum-cli` | The `adytum` binary (`run eval repl parse check oracle bench mat mlx formats pkg lsp fmt lint version`) | M0 onward |

### Not built as crates

`adytum-classes` (classdef lives in `adytum-ir`/`adytum-vm`/`adytum-core`),
`adytum-toolbox` (the `.m` toolbox lives in `stdlib/`), `adytum-gpu`
(evaluated in ADR 0011; 1.x is CPU simulation only — ADR 0015).

## 4. CLI contract

```
adytum run     script.m [-- args...]
adytum eval    "expr"
adytum repl
adytum parse   file.m [--json]
adytum check   file.m
adytum oracle  run --suite <name> --json
adytum bench   --suite <name> --json
adytum mat     ls <file.mat>
adytum mlx     extract <file.mlx> [out.m] | pack <in.m> <out.mlx>
adytum formats inspect|extract|render|disasm <file>
adytum pkg     install|list|remove|info ...
adytum lsp
adytum fmt     [--check] <file.m>
adytum lint    <file.m>
adytum version
```

### JIT fast path (adytum-jit)

Eligible scalar bodies (straight-line, branches, `while`, `for` over scalar
ranges `a:b`/`a:step:b`) are compiled with Cranelift and run only when
`jit_enabled()` is true (`ADYTUM_JIT=0` / `--jit off` disables). Eligible
ops: `Const(f64 scalar)`, `Load/Store/Pop`, `Bin(+ - * / .* ./ comparisons
& | Colon)`, `Un(Neg Not Plus)`, `Colon3`, `LoopInit/LoopNext`, `Jump/
JumpIfFalse`, `Halt`, and `Call` to scalar builtins (`abs sqrt floor ceil
min max round fix sign mod rem`, the trig/exp/log family via `libm`-wrapper
imports, `isnan isinf isfinite`, `length numel`, `sum prod mean any all`).
Arrays, indexing, general calls and non-scalar values fall back to the VM;
`scripts/jit_consistency.sh` verifies identical verdicts. A second tier
(`compile_arrays`) takes array parameters through `JitSlot`s (kind, scalar,
data pointer, length): `A(i)` reads via `CallOrIndex`, `A(i) = v` writes in
place on a private copy of the argument, `numel`/`length` return the length,
and out-of-bounds indices or wrong runtime kinds deopt back to the VM.

Exit codes: `0` success; `1` runtime error (including registered but not yet
implemented subcommands, which print `scheduled for Mx`); `2` usage error
(unknown command, missing argument); `3` validation gate failure.

## 5. Invariants

1. One binary / one library runs end-to-end: no Python runtime, no MATLAB
   install, no server.
2. License: outputs are MIT; dependencies are permissive only, enforced by
   `cargo-deny` allowlist plus bans on copyleft and BSL.
3. Benchmarks first: every layer has Track T cases and a bench score.
4. Cadence: one runnable artifact every ≤ 4 weeks; gates fail → no release.
5. Run before abstracting: the `Value` model is frozen in M2 and only extended
   additively afterwards.
6. Distribution: GitHub is the only entry point; English README first.

## 6. Track T

Each semantic point is a self-contained `.m` case executed twice: on a local
the self-developed golden corpus (`corpus/golden/`). Five
comparison dimensions: value, class, size, error behaviour, displayed text.
See `docs/compat.md` for decisions and `corpus/` for the case layout.
