# Adytum

**Repository Description**: A MATLAB-compatible .m runtime in Rust for engineers: MIT, single binary, differential-tested against Octave | 给工程师的 Rust MATLAB 兼容运行时：运行 .m 文件、MIT 许可、单一二进制、与 Octave 逐值对拍

**Topics**: `cli` · `differential-testing` · `interpreter` · `linear-algebra` · `matlab` · `matlab-compatible` · `mit-license` · `numerical-computing` · `octave` · `runtime` · `rust` · `scientific-computing`

**MATLAB-compatible runtime in Rust: MIT, single binary, differential-tested against Octave.**

**English** | [简体中文](./README.zh-CN.md)

Status: `1.0.0-alpha.1` (M0–M6: parser, bytecode VM, builtins, linear algebra, Cranelift JIT, Track T against Octave, `.mat`/`.mlx`, C ABI, WASM REPL) · Maintained: active · License: MIT

---

## 1. Project Name and Positioning

**Adytum (洞渊)** is a self-contained `.m` runtime — lexer, parser, bytecode VM and linear-algebra kernels in one repository and one binary, with no MATLAB license, no GPL code and no Python dependency.

- Written for engineers who need to run or embed `.m` code without a MATLAB licence.
- MIT-licensed so it can be embedded in closed-source hosts.
- `docs/compat.md` is the single record of what is currently tested.

## 2. Project Introduction

MATLAB's language is widely used in engineering and research, yet its runtime is proprietary and licence-bound; existing open runtimes are copyleft or incomplete for embedding. Adytum keeps the core small and auditable: a hand-written lexer and parser, a bytecode VM, column-major arrays with MATLAB class rules, and a differential test track (Track T) whose expected results come from GNU Octave run as an external oracle.

**Applies to**: running `.m` scripts, embedding `.m` evaluation in Rust or C hosts, and differential verification against Octave.  
**Does not apply to**: Simulink model execution, proprietary toolboxes, or GUI apps. Those are out of scope.

**Strengths**: MIT throughout; single binary; Octave-diffed semantics.  
**Limits**: alpha-stage MATLAB compatibility subset (see `docs/compat.md` for the tested surface); no GUI, no Simulink, no GPU backend yet. Run `adytum oracle run --suite core --json` to check semantics against the committed Octave goldens.

## 3. Core Features

| Feature | Trigger | Result |
| --- | --- | --- |
| Version / help contract | `adytum --version`, `adytum --help` | Prints `adytum <version>` and command help; exit code 0 |
| Smoke benchmark | `adytum bench --suite smoke --json` | One-line `adytum.bench/v1` JSON report with machine info and case results |
| Parse `.m` input | `adytum parse <file.m> [--json]` | `adytum.parse/v1` report with diagnostics (`A1xx`/`A2xx`) |
| Check `.m` input | `adytum check <file.m>` | Parse diagnostics without running code |
| Evaluate `.m` | `adytum run <file.m>` / `adytum eval "<code>"` / `adytum repl` | Executes scripts and function files on the bytecode VM |
| Differential oracle suite | `adytum oracle run --suite <core\|builtins\|linalg\|program\|sparse> --json` | Track T compares Adytum against committed GNU Octave goldens and reports per-case equality |

Exit codes: `0` success · `1` runtime error / not yet available · `2` usage error · `3` validation gate failure.

## 4. Core Characteristics

| Characteristic | Evidence |
| --- | --- |
| One binary, no runtime dependency | `cargo build --release` produces `target/release/adytum`; no Python, no JVM, no MATLAB |
| Licence-clean embedding | MIT `LICENSE`; `deny.toml` blocks copyleft dependencies |
| Semantics pinned by differential tests | Track T cases compare value, class, size, error behaviour and displayed text against GNU Octave |
| Column-major value model | `adytum-core` defines `Dims` and the column-major `NumericArray` |

## 5. Design Details and Engineering Trade-offs

- **Bytecode VM first, JIT later** ([ADR 0003](./docs/adr/0003-bytecode-vm-first.md)): faster to reach semantic coverage; an optional Cranelift JIT is a later performance step.
- **Column-major values** ([ADR 0004](./docs/adr/0004-column-major-values.md)): matches MATLAB memory layout so linear-algebra kernels and `size`/indexing rules stay natural.
- **Rust** ([ADR 0001](./docs/adr/0001-rust.md)): memory safety without a GC and a clean C ABI for embedding.
- **MIT** ([ADR 0002](./docs/adr/0002-mit-license.md)): embedding in closed-source hosts is the point; copyleft sources are not linked.
- **Octave as an external oracle, never linked**: GNU Octave is GPL, so it runs only as a separate local process for Track T; no Octave code or test files enter the repository.

## 6. Tech Stack and Dependency List

| Layer | Choice | Constraint |
| --- | --- | --- |
| Language | Rust | Edition 2024, MSRV 1.85 (`Cargo.toml`) |
| Build | Cargo workspace, resolver 3 | `cargo build --release` |
| Lint / policy | `rustfmt`, `clippy -D warnings`, `cargo-deny` | `Makefile`, `clippy.toml`, `deny.toml` |
| Runtime dependency | `serde_json` (bench/CLI JSON) | See [THIRD-PARTY.md](./THIRD-PARTY.md) |
| External test oracle | GNU Octave | Local only; never linked or redistributed |

Exact dependency versions are in `Cargo.lock`; licence inventory is in [THIRD-PARTY.md](./THIRD-PARTY.md).

## 7. Installation and Deployment

Requirements: Rust 1.85+ (stable), `cargo`, and `git`. No system library is required: HDF5 for `.mat` v7.3 is the pure-Rust `hdf5-pure`.

```sh
git clone https://github.com/ntars/adytum.git
cd adytum
cargo build --release --locked
./target/release/adytum --version
```

Expected output: `adytum 1.0.0-alpha.1`. Upgrade with `git pull && cargo build --release --locked`; remove with `cargo clean` and delete the clone. There is no container image or package registry publication at M0.

## 8. Quick Start

```sh
cargo run --release -p adytum-cli -- bench --suite smoke --json
```

Expected output (one JSON line, fields abridged):

```text
{"schema":"adytum.bench/v1","suite":"smoke","cases":[{"name":"...","passed":true}],"metrics":[...]}
```

## 9. Configuration

No configuration file or environment variable is read at M0. Behaviour is selected entirely by CLI arguments; `--json` switches report output to machine-readable JSON. Unknown flags exit with code `2`.

## 10. API and Module Reference

Full API reference: [docs/api.md](./docs/api.md). CLI and report schemas are described there and in the rustdoc of each crate.

| Crate | Responsibility |
| --- | --- |
| `adytum-core` | `Dims`, column-major `NumericArray`, shared `AdytumError` |
| `adytum-syntax` | Lexer, parser, AST, diagnostics (`A1xx`/`A2xx`) |
| `adytum-ir` | Intermediate representation consumed by the VM |
| `adytum-vm` | Bytecode virtual machine and value model |
| `adytum-builtins` | Built-in functions and constants |
| `adytum-linalg` | Matrix and linear-algebra kernels |
| `adytum-bench` | Benchmark harness (`adytum.bench/v1`) |
| `adytum-cli` | `adytum` binary and integration tests |

## 11. Directory Structure

```text
crates/            15 workspace crates (core, syntax, ir, vm, builtins, linalg, mat, mat73, mlx, jit, wasm, capi, bench, cli)
docs/              architecture, API, compatibility, naming, release, ADRs
bench/             benchmark harness documentation and records
corpus/            input corpus manifest and hashes
.github/           CI workflow, issue and PR templates, CODEOWNERS
CHANGELOG.md       user-visible changes
```

## 12. Performance

Measured on 2026-12-19 (`bench/README.md`): the `smoke` suite passes **6 / 6** cases. This is a correctness harness, not a performance claim; latency and throughput numbers will be recorded per milestone with machine details in `bench/README.md`.

## 13. Security and Privacy

Adytum runs entirely locally: it does not open network connections, collect telemetry or upload files. The parser and VM are written in safe Rust (`unsafe_code = "forbid"` in the workspace). Report vulnerabilities privately through GitHub Security Advisories as described in [SECURITY.md](./SECURITY.md).

## 14. Compatibility

| Platform | Status |
| --- | --- |
| Linux x86_64 / aarch64 | Built and tested in CI |
| macOS x86_64 / aarch64 | Built and tested in CI |
| Windows x86_64 | Built and tested in CI |

Not supported: 32-bit targets, big-endian targets, GPUs, and MATLAB proprietary toolboxes. Runtime compatibility with `.m` files is tracked item by item in [docs/compat.md](./docs/compat.md).

## 15. Known Issues and Limitations

- Status is **1.0.0-alpha.1**: evaluation, Track T, `.mat`/`.mlx`, C ABI and WASM bindings exist; the remaining gaps are tracked in the checklist and `docs/compat.md` (classdef edge semantics, table/string function breadth, GPU backend).
- Syntax support covers the subset recorded in `CHANGELOG.md`; unsupported syntax returns `A1xx`/`A2xx` diagnostics or exits `1`.
- No MATLAB or Octave compatibility is claimed beyond the cases listed in `docs/compat.md`.

## 16. Changelog

See [CHANGELOG.md](./CHANGELOG.md). Versions follow Semantic Versioning; tags carry no `v` prefix; pre-release tags such as `1.0.0-alpha.2` are annotated.

## 17. Future Roadmap

> Items below are plans, not commitments.

| Milestone | Scope | Status |
| --- | --- | --- |
| M1 | Lexer/parser, `.m` syntax corpus, `parse` report | Done |
| M2 | Value model, bytecode VM, `run` / `eval` / `repl` | Done |
| M3 | Built-ins and Track T differential suite against Octave | Done |
| M4 | Linear algebra and array kernels | Done |
| M5 | Copy-on-write kernels, optional Cranelift JIT, benchmark gates | Done (scalar JIT subset) |
| M6+ | `.mat` v5/v6/v7.3, `.mlx`, C ABI, WASM REPL, classdef/string/table basics | In progress |

## 18. Contributing

Development setup, branch model, commit message rules (Conventional Commits) and pull-request requirements are in [CONTRIBUTING.md](./CONTRIBUTING.md). Community expectations are in [CODE_OF_CONDUCT.md](./CODE_OF_CONDUCT.md); issues use the templates under `.github/ISSUE_TEMPLATE/`.

## 19. License

Copyright © 2026 Adytum contributors. Licensed under MIT (SPDX: `MIT`). The full text is in [LICENSE](./LICENSE). Adytum is not affiliated with or endorsed by MathWorks.

## 20. THIRD-PARTY.md Compliance Statement

Third-party dependencies, their licences and the Octave-oracle boundary are listed in [THIRD-PARTY.md](./THIRD-PARTY.md).

## Related Files

- [README.zh-CN.md](./README.zh-CN.md) — Simplified Chinese edition
- [docs/architecture.md](./docs/architecture.md) — architecture and crate boundaries
- [docs/api.md](./docs/api.md) — API and CLI reference
- [docs/compat.md](./docs/compat.md) — tested compatibility record
- [docs/naming.md](./docs/naming.md) · [docs/release.md](./docs/release.md)
- [CONTRIBUTING.md](./CONTRIBUTING.md) · [SECURITY.md](./SECURITY.md) · [CODE_OF_CONDUCT.md](./CODE_OF_CONDUCT.md)
