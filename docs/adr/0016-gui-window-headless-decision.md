# ADR 0016: Interactive Figure Window — Headless-Only in 1.x

- Status: accepted
- Date: 2026-12-29
- Related: MB2-05, `docs/compat.md` "Interactive graphics window"

## Context

MB2-05 offers two routes: an optional `--features gui` window crate
(`winit` + `softbuffer`) or an explicit written decision that 1.x stays
headless. The 1.x constraints:

- single pure-Rust binary, MIT, no network at runtime;
- offline builds: no GUI stack is vendored in this tree and CI is headless;
- `winit`/`softbuffer` would add a windowing/event-loop dependency and
  platform backends to the default dependency graph, and a window cannot be
  exercised in the headless CI runners.

## Decision

1.x ships **headless-only**: no interactive window, no `gui` Cargo feature,
no `adytum-gui` crate. The M3 criterion is "headless export is the
contract":

- figures are in-memory `Figure` objects; `figure('Visible','off')` is
  accepted, `drawnow` is a no-op;
- export: `saveas`/`print` to `.png`, `.svg`, `.pdf` and now **`.eps`**
  (`-deps`), plus the `exportgraphics` alias;
- interactive zoom/pan/data cursors are not provided.

## Consequences

- No GUI symbols in the default binary (`cargo tree` has no windowing crate).
- `docs/compat.md` / `docs/manual/03-plotting.md` state the headless
  contract and the EPS export.
- Revisiting the window needs a new ADR and a `gui`-gated crate.
