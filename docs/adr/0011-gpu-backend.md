# ADR 0011: GPU Backend — Deferred with Evaluation Record

- Status: evaluated, deferred
- Date: 2026-12-21

## Context

The checklist lists GPU as M6+ 后置 ("评估 wgpu/CubeCL；先 gpuArray 最小语义").
Evaluation was performed on 2026-12-21:

| Candidate | License | Fit |
|---|---|---|
| `wgpu` 31.0 (Rust, WebGPU abstraction) | MIT OR Apache-2.0 (allowed) | portable CPU/NV/AMD/Apple backend; requires async runtime and shader pipeline |
| `cubecl` | MIT/Apache (to verify) | compute-focused, WGSL/CUDA; early API, less stable |

## Decision

- Do not add a GPU backend to the M6 core. The Rust dependency graph stays
  on `cranelift` (JIT) and `flate2` (.mat); adding `wgpu` pulls in an async
  runtime and ~40 transitive crates and would double CI build time.
- Record the evaluation here; GPU remains a separately scoped project with
  its own ADR, benchmark gate and `gpuArray` semantics (逐元素 + 矩阵乘) as
  the checklist requires ("逐项另立 ADR 与判据").

## Consequences

- `adytum` stays a single CPU binary with optional JIT; GPU work is a future
  crate `adytum-gpu` behind a Cargo feature.
