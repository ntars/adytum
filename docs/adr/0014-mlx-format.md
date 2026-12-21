# ADR 0014: `.mlx` Read/Write — Deferred

- Status: accepted (minimal implementation)
- Date: 2026-12-21

## Context

`.mlx` is a MATLAB Live Script: an OPC package (ZIP) containing XML parts
(`document.xml`, `section1.xml`, embedded `.m` code, outputs, images) with
a MATLAB-specific schema. Implementing it needs a ZIP/zip64 crate and an
XML parser plus a rendering model for outputs; none of these are in the
current dependency graph.

## Decision

- Implement the minimal round trip in `adytum-mlx` with the `zip` crate
  (MIT): read `matlab/document.xml` and extract `<w:t>` code runs, write a
  minimal OPC package with the embedded `.m` code.
- CLI: `adytum mlx extract <file.mlx> [out.m]` and
  `adytum mlx pack <in.m> <out.mlx>`.
- Gate: round-trip extract(pack(code)) == code (covered by crate tests);
  a real MATLAB-generated fixture is still needed for full verification.

## Consequences

- `.m` scripts remain the canonical source format; `.mlx` is a packaging
  wrapper, not a semantic extension. Images, rich outputs and interactive
  controls are not handled.
