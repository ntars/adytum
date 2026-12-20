# ADR 0007: Optional JIT — Cranelift for Straight-Line Scalar Bytecode

- Status: accepted (M5)
- Date: 2026-12-20

## Context

The M2 bytecode VM is the semantic reference. Performance-sensitive scalar
code benefits from machine code, but a JIT must never change observable
results and must not compromise the workspace's `unsafe_code = "forbid"`.

## Decision

- Use Cranelift (`cranelift`, `cranelift-jit`, `cranelift-module`,
  `cranelift-native` 0.138.x), licensed Apache-2.0 WITH LLVM-exception —
  allowed by `deny.toml`.
- New crate `adytum-jit` is the only crate allowed to opt out of the
  workspace `unsafe_code = "forbid"`; its `unsafe` surface is limited to the
  single `extern "C" fn() -> f64` call boundary of a finalised JIT module.
- Eligibility is narrow at M5: a straight-line body of scalar doubles using
  `Const(Double)`, `Load`, `Store`, `Bin(+ - * /)`, `Un(Neg)`, `Pop`, `Halt`,
  at most 64 variables. Everything else returns `JitResult::NotEligible` and
  the VM runs as before, so the VM remains the reference path.
- Arithmetic maps directly to IEEE `fadd/fsub/fmul/fdiv/fneg`, matching the
  VM's real-arithmetic path (`1/0 = Inf`, `0/0 = NaN`, no complex promotion).
- Tests and the bench smoke case compile the same `FunctionCode` on both
  paths and require bit-equal results.

## Consequences

- The semantics contract is unchanged: JIT is an optimisation over the same
  bytecode, never a second language definition.
- Loops, calls, arrays and complex values stay on the VM until a later
  milestone extends eligibility together with VM/JIT differential tests.
