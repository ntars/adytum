# Changelog

All notable changes to Adytum are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow Semantic Versioning without a `v` prefix.

## [Unreleased]

### Added

- Workspace skeleton with eight crates (`adytum-core`, `adytum-syntax`,
  `adytum-ir`, `adytum-vm`, `adytum-builtins`, `adytum-linalg`,
  `adytum-bench`, `adytum-cli`).
- `adytum` CLI contract: `--version`, `--help`, subcommand stubs with
  milestone messages, exit codes 0/1/2/3.
- `adytum bench --suite smoke --json` emitting one-line `adytum.bench/v1`.
- Corpus manifest and oracle metadata tooling.
- Project documentation, CI workflow, `deny.toml` license allowlist and
  release Makefile.
- `adytum-syntax`: hand-written lexer (numbers incl. hex/imaginary, strings,
  transpose disambiguation, `...` continuations, `%` / `%{ %}` comments,
  whitespace-aware tokens) and recursive-descent parser (assignments,
  control flow, functions, anonymous handles, matrix/cell literals,
  command syntax, `arguments` / `classdef` opaque blocks) with `A1xx`/`A2xx`
  diagnostics and statement-boundary recovery.
- `adytum parse <file.m> [--json]` / `adytum check <file.m>` emitting the
  `adytum.parse/v1` report.
- Syntax corpus: 25 valid and 7 error cases under `corpus/cases/syntax*`,
  registered with SHA-256 hashes in `corpus/manifest.json`.

## [1.0.0-alpha.1] - 2026-12-19

### Added

- Initial M0 skeleton: core `Dims`, column-major `NumericArray`, shared
  `AdytumError`; CLI and benchmark harness stubs.
