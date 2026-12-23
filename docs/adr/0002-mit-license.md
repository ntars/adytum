# ADR 0002: License — MIT with a Permissive Dependency Allowlist

- Status: accepted
- Date: 2026-12-19

## Context

The closest free `.m` runtime, GNU Octave, is GPLv3; Scilab is CeCILL-2.1;
RunMat is BSL 1.1. A host that wants to embed a MATLAB-compatible runtime in a
closed-source product has no permissive option. That gap is the reason Adytum
exists.

## Decision

- Project license: MIT (`Copyright © 2026 Adytum contributors`).
- Dependency allowlist: MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception,
  BSD-2-Clause, BSD-3-Clause, ISC, Unicode-3.0, Unicode-DFS-2016, Zlib.
- Copyleft (GPL/LGPL/AGPL), BSL and SSPL are rejected by `deny.toml`.
- All corpus cases and goldens are self-authored in this repository (MIT);
  no external runtime, third-party test suite or foreign corpus is used or
  vendored.
- Every direct dependency is listed in `THIRD-PARTY.md`.

## Consequences

- `cargo deny check` is a merge gate.
- A dependency that is dual-licensed (for example `MIT OR Apache-2.0`) is
  acceptable because at least one allowed option is available.
- Contributions are accepted under MIT; provenance of corpus cases must be
  self-written.
