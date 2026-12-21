# ADR 0014: `.mlx` Read/Write — Deferred

- Status: evaluated, deferred
- Date: 2026-12-21

## Context

`.mlx` is a MATLAB Live Script: an OPC package (ZIP) containing XML parts
(`document.xml`, `section1.xml`, embedded `.m` code, outputs, images) with
a MATLAB-specific schema. Implementing it needs a ZIP/zip64 crate and an
XML parser plus a rendering model for outputs; none of these are in the
current dependency graph.

## Decision

- Keep `.mlx` at the checklist's "低优先" position and defer via this ADR.
- When added, use a permissive ZIP crate (MIT/Apache) and a streaming XML
  parser; only round-trip `.m` code and text outputs at first, images and
  interactive controls later. Gate: MATLAB-created `.mlx` loads and its
  embedded `.m` can be extracted and run on Adytum.

## Consequences

- `.m` scripts remain the canonical source format; `.mlx` is a packaging
  wrapper, not a semantic extension.
