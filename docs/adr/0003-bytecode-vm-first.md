# ADR 0003: Bytecode VM First, JIT Later

- Status: accepted
- Date: 2026-12-19

## Context

A tree-walking evaluator is quick to write but makes MATLAB semantics
(workspaces, `eval`, `end`-dependent indexing, cs-lists) expensive to fix
later. A JIT first would multiply the semantic surface before the language
core is correct.

## Decision

1. M1: lexer/parser producing a spanned AST/CST.
2. M2: lower to a bytecode IR executed by a stack-based VM with explicit
   frames, constant pool and exception table. The instruction set is additive
   only after M2.
3. M5: optional Cranelift JIT for hot functions, with the VM kept as the
   reference path; JIT and VM results must agree.

## Consequences

- Semantics are expressed once, in bytecode, and testable without machine code.
- The VM is the fallback whenever a JIT guard fails.
- Performance work starts only after the value model is frozen (M2).
