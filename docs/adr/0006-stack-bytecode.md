# ADR 0006: Bytecode Shape — Stack Machine with Embedded Constants

- Status: accepted
- Date: 2026-12-19

## Context

ADR 0003 chose a bytecode VM first. The M2 instruction set needs to express
MATLAB's dynamic semantics: variable-first name resolution, `end` inside
index expressions, call-or-index dispatch, cs-list expansion, try/catch and
multi-output calls.

## Decision

- Stack machine: one operand stack per frame; instructions pop operands and
  push results. Constants live inline as `Insn::Const(Value)` (a constant
  pool can replace them later without changing semantics).
- Control flow: absolute `Jump`/`JumpIfFalse` targets plus backpatched fixups
  for `break`/`continue` and short-circuit `&&`/`||`.
- Indexing: `EndPush` snapshots the target dimensions before arguments are
  evaluated; `EndVal(dim)` reads them. `CallOrIndex` decides at runtime
  whether a loaded value is a function handle (call) or an array (index).
- cs-list: `CellExpand` pushes a cell's elements and records an expansion
  span on the frame; `pop_slots` flattens expansions for call arguments,
  matrix construction and indexing.
- Assignment: chained lvalues re-evaluate container prefixes and use
  per-statement temp slots (`StoreTemp`/`LoadTemp`) for write-back.
- Exceptions: `TryPush(handler)` records the stack depth and handler pc;
  runtime errors unwind to the nearest handler and push an `MException`
  struct value.
- Function table: a `Unit` owns `main` plus local/anonymous functions; a
  handle stores an index into that table, and `shift_anonymous` rebases
  indices when a unit is merged into a session.

## Consequences

- The instruction set is small and testable; new operators add instructions
  without changing existing ones.
- A future JIT consumes the same bytecode as its type-specialization input.
