# ADR 0008: Random Numbers — MT19937 with Documented Sequence Difference

- Status: accepted
- Date: 2026-12-20

## Context

MATLAB/Octave `rand`/`randn`/`randi`/`rng` need a reproducible generator per
session. MATLAB's default "twister" is MT19937 seeded through an algorithm
that MATLAB does not fully specify, so bit-identical streams across
implementations cannot be guaranteed from the public contract.

## Decision

- Use standard MT19937 (`init_genrand`, as in `mt19937ar`): seed 0 by
  `rng('default')`, any numeric seed via `rng(s)`, and a time-derived seed
  for `rng('shuffle')`.
- `rand` consumes two 32-bit draws per double for 53 random bits in `[0,1)`.
- `randn` uses Box-Muller with a cached second sample (per VM instance).
- `randi([lo hi], ...)` maps 32-bit draws modulo the interval.
- The generator state lives in the VM (`Vm::rng`), so sessions are
  independent and REPL state persists across lines.
- The sequence is **not** claimed to match MATLAB bit-for-bit; that
  difference is documented in `docs/compat.md`, and Track T tests only
  properties (determinism after `rng(seed)`, bounds, shapes, moments).

## Consequences

- Reproducibility within Adytum is guaranteed across platforms.
- Switching to a MATLAB-compatible seeding/stream later is an additive
  change behind `rng(...)` options (e.g. `'twister'`).
