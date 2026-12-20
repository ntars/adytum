# ADR 0005: Value Storage — Specialized Arrays per Class

- Status: accepted
- Date: 2026-12-19

## Context

The M2 value model must hold double, complex, single, signed/unsigned integer,
logical and char arrays plus cell, struct and function handles. A tagged union
per element would complicate class rules and memory layout; MATLAB keeps one
typed buffer per array.

## Decision

- One storage type per numeric class, each holding a `Dims` and a
  column-major `Vec` of its element type: `NumericArray` (`f64`),
  `ComplexArray` (`Vec<Complex>` with separate `re`/`im`), `SingleArray`
  (`f32`), `IntArray` (`i64` values saturated to the `IntKind` bounds on
  construction and arithmetic), `LogicalArray` (`bool`), `CharArray` (`u16`
  UTF-16 code units).
- `Value` is an enum over these storage types plus `CellArray` (elements are
  `Value`), `StructArray` (ordered fields, slot layout
  `data[element * nfields + field]`), `FunctionHandle` and the internal
  `Colon` marker.
- No NaN-boxing or per-element tagging at M2; small-value optimizations are
  deferred until after the value-model freeze.
- Arithmetic promotes to a common computation type (complex `f64`), then
  converts back to the promoted storage class; integer results round half
  away from zero and saturate (MATLAB rules).

## Consequences

- Class and size queries are O(1) and independent of element values.
- Copy-on-write (`Arc`) is an implementation detail added later without
  changing this public shape.
