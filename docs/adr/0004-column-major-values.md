# ADR 0004: Column-Major Values with Two-Dimensional Minimum

- Status: accepted
- Date: 2026-12-19

## Context

MATLAB and Octave share the same memory order and array shape rules. Getting
these wrong poisons every later layer: indexing, `end`, `reshape`, display,
BLAS calls and Track T size comparisons.

## Decision

- Every array is at least two-dimensional (`ndims >= 2`); a single dimension
  gains a trailing `1`, and trailing `1`s beyond the second are trimmed.
- Storage is column-major: element `(r, c)` of an `m x n` matrix is at index
  `r + c * m` (0-based).
- `Dims` records the dimension list; `numel` is the product of all entries.
- The empty array is `0x0`; an empty value keeps its class (for example
  `zeros(0, 3)` is a `double` with dims `[0, 3]`).
- Values are copied semantically on assignment/argument passing; storage may
  be shared via `Arc`/copy-on-write once correctness is established.

## Consequences

- `Dims::as_slice()` always has length ≥ 2.
- Display, `size`, `numel`, `length` and indexing derive from one source of
  truth.
- Future optimizations (small-vector specialization, scalar slots) must
  preserve these observable rules.
