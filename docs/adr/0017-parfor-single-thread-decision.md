# ADR 0017: `parfor` Execution in 1.x — Sequential, Single Thread

- Status: accepted
- Date: 2026-12-29
- Related: MB2-06, `docs/compat.md` "single-threaded" note

## Context

MB2-06 offers two routes: a minimal `std::thread` thread pool for `parfor`
(independent iterations only, sequential fallback when independence cannot be
proven), or a written decision that `parfor` stays sequential in 1.x with a
performance bound documented.

The 1.x constraints: single pure-Rust binary, deterministic results, no
shared-write semantics surprises, and the VM is an interpreter sharing one
mutable workspace (`Value` buffers are copy-on-write `Arc<Vec<f64>>`).
Adding threads would need workspace partitioning plus a check for captured
writes, and would make the interpreter path non-deterministic in error
ordering.

## Decision

1.x keeps `parfor` sequential (single thread):

- `parfor` parses and executes exactly like `for` (same iteration order and
  results);
- `maxNumCompThreads()` returns 1;
- `parfor` is a loop construct, not a parallelism promise.

Performance bound (same machine, release): `for_loop_1e7` ~5–7 ms with the
scalar JIT, `for k = 1:1e6` with `s = s + k` ~1.3–2 ms (big suite), so the
single-thread ceiling is documented rather than hidden.

## Consequences

- Deterministic results; no thread-pool dependency (`cargo tree` unchanged).
- `docs/compat.md`, `docs/usability.md` and `bench/README.md` state the
  single-thread contract; a future parallel backend needs a new ADR and a
  benchmark gate.
