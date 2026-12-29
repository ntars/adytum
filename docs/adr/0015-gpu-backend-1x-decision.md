# ADR 0015: GPU Backend for 1.x — CPU Simulation Only (Permanent Decision)

- Status: accepted
- Date: 2026-12-29
- Supersedes scope of: ADR 0011 (deferred evaluation, 2026-12-21)

## Context

MB2-08 asks for a decision before any implementation: a real GPU backend
(`adytum-gpu`, feature-gated, Metal/Vulkan behind it) or a written,
permanent decision that 1.x is CPU-only. The 1.x constraints are:

- single pure-Rust binary, MIT, no network at runtime;
- offline/CI builds without a GPU (GitHub-hosted runners have no GPU);
- the dependency budget is deliberately small (cranelift, flate2, zip, ...);
  `wgpu` alone pulls an async runtime and dozens of crates, and no
  pure-Rust GPU crate is vendored for offline builds here.

## Decision (Plan B)

For 1.x, GPU is **CPU simulation only — permanently**; there will be no
hardware GPU backend and no `adytum-gpu` crate or Cargo feature:

- `gpuArray(x)` / `gather(x)` are the identity on CPU arrays;
- `isgpuarray(x)` is `false`; `class(gpuArray(1))` is `double`;
- `gpuDeviceCount()` returns `0`; `gpuDevice()` returns the simulated
  device struct (`Name='Adytum CPU fallback'`, `Simulated=true`);
- no crate depends on a GPU stack (`cargo tree` carries no GPU crates);
- documentation states "no GPU hardware acceleration" (README, README.zh-CN,
  `docs/compat.md`, `docs/usability.md`).

Any future GPU work needs a new ADR, a benchmark gate and its own goldens;
the existing `gpu` suite (6 cases) guards the simulation semantics.

## Consequences

- Users get consistent results with `gpuArray` calls but no speed-up; the
  documentation says so plainly rather than implying acceleration.
- `docs/compat.md` GPU section records the decision and the `gpuDeviceCount() = 0`
  contract; ADR 0011 remains as the original evaluation record.
