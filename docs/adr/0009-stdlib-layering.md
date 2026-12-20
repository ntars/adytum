# ADR 0009: Rust Builtins vs Repository `.m` Library

- Status: accepted
- Date: 2026-12-20

## Context

MATLAB ships a large library of `.m` files. Adytum can implement functions
in Rust (`adytum-builtins`) or ship `.m` sources in a repo-local `stdlib/`
loaded at startup. Both have trade-offs: Rust is fast and self-contained,
`.m` is easier to port and matches MATLAB semantics that are themselves
written in `.m` (e.g. `mean`, `std`).

## Decision

- Core operators, array constructors, indexing-adjacent functions, basic
  math/trig (via `f64`/`Complex`), string primitives, and formatting stay in
  Rust (`adytum-builtins`).
- Functions whose MATLAB definitions are thin wrappers over core primitives
  may be moved to `stdlib/*.m` (MIT, self-written) once the loader is wired;
  no `stdlib/` is shipped yet at M3/M4.
- Resolution order for a name (from the checklist path order): local
  workspace variable → local/nested function → `private/` → package
  (`+pkg/`) → search path (`addpath`) → Rust builtin. A user or path `.m`
  file therefore shadows a builtin of the same name, which is the MATLAB
  behaviour.
- `stdlib/` sources, when added, must be self-authored MIT code and
  registered in `corpus/manifest.json` like any other `.m` file.

## Consequences

- Builtin coverage is not blocked on the loader; `stdlib/` can grow later
  without changing the public API.
- `which`/`exist` report "built-in" or the resolved file path accordingly.
