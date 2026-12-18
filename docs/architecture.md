# Adytum Architecture

Status: living document, first version at M0 (2026-12-19).

## 1. Goal

One repository, one binary, one MIT-licensed runtime that reads `.m`, evaluates
it with MATLAB-compatible semantics, and reports machine-checkable results.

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

## 3. Workspace crates (M0 creates eight)

| Crate | Responsibility | Delivery |
|---|---|---|
| `adytum-core` | Value model: `Dims`, numeric arrays, logical, char, cell, struct, function handles; `AdytumError`; class precedence | M0 start, frozen in M2 |
| `adytum-syntax` | Lexer + parser + CST/AST + spans + diagnostic recovery | M1 |
| `adytum-ir` | Name resolution, scopes, constant pool, bytecode | M2 |
| `adytum-vm` | Frames and call stack, indexing/assignment, cs-lists, try/catch, global/persistent | M2/M3 |
| `adytum-builtins` | Operators, builtin table, display formatting | M3/M4 |
| `adytum-linalg` | Dense LU/QR/Cholesky/SVD/eig and operator kernels | M4 |
| `adytum-bench` | `adytum.bench/v1` harness, `adytum.oracle/v1` runner, corpus manifest | M0 onward |
| `adytum-cli` | The `adytum` binary | M0 onward |

### Deferred crates (not in M0–M4)

`adytum-jit` (M5, Cranelift), `adytum-mat` (M6+, `.mat` v5/v7),
`adytum-classes` (M6, `classdef`), `adytum-toolbox` (deferred `.m` subset),
`adytum-gpu` (M6+ evaluation), `adytum-capi` (cdylib + C header).

## 4. CLI contract

```
adytum run     script.m [-- args...]
adytum eval    "expr"
adytum repl
adytum parse   file.m [--json]
adytum check   file.m
adytum oracle  run --suite <name> --json
adytum bench   --suite <name> --json
adytum version
```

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
GNU Octave (external oracle, never vendored or linked) and on Adytum. Five
comparison dimensions: value, class, size, error behaviour, displayed text.
See `docs/compat.md` for decisions and `corpus/` for the case layout.
