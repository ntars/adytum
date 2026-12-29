# Adytum

**Repository Description**: A self-developed MATLAB-compatible .m runtime in Rust for engineers: MIT, single binary, self-authored golden corpus | 自主研制的 Rust MATLAB 兼容运行时：运行 .m 文件、MIT 许可、单一二进制、全自研语料与黄金值

**Topics**: `cli` · `golden-corpus` · `interpreter` · `linear-algebra` · `matlab` · `matlab-compatible` · `mit-license` · `numerical-computing` · `runtime` · `rust` · `scientific-computing`

**MATLAB-compatible runtime in Rust: MIT, single binary, 100% self-developed corpus and goldens.**

**English** | [简体中文](./README.zh-CN.md)

Status: `1.0.0` (M0–M6: parser, bytecode VM, builtins, linear algebra, Cranelift JIT, Track T self-developed golden corpus, `.mat`/`.mlx`, C ABI, WASM REPL) · Maintained: active · License: MIT

---

## 1. Project Name and Positioning

**Adytum (洞渊)** is a self-contained `.m` runtime — lexer, parser, bytecode VM and linear-algebra kernels in one repository and one binary, with no MATLAB license, no GPL code and no Python dependency.

- Written for engineers who need to run or embed `.m` code without a MATLAB licence.
- MIT-licensed so it can be embedded in closed-source hosts.
- `docs/compat.md` is the single record of what is currently tested.

## 2. Project Introduction

MATLAB's language is widely used in engineering and research, yet its runtime is proprietary and licence-bound; existing open runtimes are copyleft or incomplete for embedding. Adytum keeps the core small and auditable: a hand-written lexer and parser, a bytecode VM, column-major arrays with MATLAB class rules, and a self-developed golden test track (Track T): all cases, expected values and generators are authored and recorded entirely within this repository (MIT), with no external oracle or foreign corpus.

**Applies to**: running `.m` scripts, embedding `.m` evaluation in Rust or C hosts, and self-developed golden verification.  
**Does not apply to**: Simulink model execution, proprietary toolboxes, or GUI apps. Those are out of scope.

**Strengths**: MIT throughout; single binary; 100% self-developed corpus and goldens.  
**Limits**: MATLAB compatibility subset (see `docs/compat.md` for the tested surface); no GUI, no Simulink, no GPU hardware acceleration (CPU simulation only; see [ADR 0015](./docs/adr/0015-gpu-backend-1x-decision.md)). Run `adytum oracle run --suite core --json` to check semantics against the committed self-developed goldens.

## 3. Core Features

| Feature | Trigger | Result |
| --- | --- | --- |
| Version / help contract | `adytum --version`, `adytum --help` | Prints `adytum <version>` and command help; exit code 0 |
| Smoke benchmark | `adytum bench --suite smoke --json` | One-line `adytum.bench/v1` JSON report with machine info and case results |
| Parse `.m` input | `adytum parse <file.m> [--json]` | `adytum.parse/v1` report with diagnostics (`A1xx`/`A2xx`) |
| Check `.m` input | `adytum check <file.m>` | Parse diagnostics without running code |
| Evaluate `.m` | `adytum run <file.m>` / `adytum eval "<code>"` / `adytum repl` | Executes scripts and function files on the bytecode VM |
| Self-developed golden suite | `adytum oracle run --suite <core\|builtins\|linalg\|program\|sparse\|lang\|toolbox\|io\|table\|formats\|plot\|gpu> --json` | Track T compares Adytum against committed self-authored goldens and reports per-case equality |
| Formats | `adytum formats inspect\|extract\|render\|disasm <file>` | Inspect/extract/render `.mat/.mlx/.fig/.slx/.p/.mlapp/.sldd` containers |
| Packages | `adytum pkg install\|list\|remove\|info ...` | Install local packages with `+namespace` functions |
| Language server | `adytum lsp` | LSP (JSON-RPC over stdio): diagnostics and completion |
| Format / lint | `adytum fmt [--check] <file.m>`, `adytum lint <file.m>` | Whitespace normalization; parse diagnostics and warnings |

Exit codes: `0` success · `1` runtime error / not yet available · `2` usage error · `3` validation gate failure.

## 4. Core Characteristics

| Characteristic | Evidence |
| --- | --- |
| One binary, no runtime dependency | `cargo build --release` produces `target/release/adytum`; no Python, no JVM, no MATLAB |
| Licence-clean embedding | MIT `LICENSE`; `deny.toml` blocks copyleft dependencies |
| Semantics pinned by self-developed goldens | Track T cases compare value, class, size, error behaviour and displayed text against self-authored goldens |
| Column-major value model | `adytum-core` defines `Dims` and the column-major `NumericArray` |

## 5. Design Details and Engineering Trade-offs

- **Bytecode VM first, JIT later** ([ADR 0003](./docs/adr/0003-bytecode-vm-first.md)): faster to reach semantic coverage; an optional Cranelift JIT is a later performance step.
- **Column-major values** ([ADR 0004](./docs/adr/0004-column-major-values.md)): matches MATLAB memory layout so linear-algebra kernels and `size`/indexing rules stay natural.
- **Rust** ([ADR 0001](./docs/adr/0001-rust.md)): memory safety without a GC and a clean C ABI for embedding.
- **MIT** ([ADR 0002](./docs/adr/0002-mit-license.md)): embedding in closed-source hosts is the point; copyleft sources are not linked.
- **Self-developed corpus only (自研语料)**: all cases, goldens, generators and documentation are authored in this repository under MIT; no foreign corpus, external oracle or third-party test suite is used.

## 6. Tech Stack and Dependency List

| Layer | Choice | Constraint |
| --- | --- | --- |
| Language | Rust | Edition 2024, MSRV 1.85 (`Cargo.toml`) |
| Build | Cargo workspace, resolver 3 | `cargo build --release` |
| Lint / policy | `rustfmt`, `clippy -D warnings`, `cargo-deny` | `Makefile`, `clippy.toml`, `deny.toml` |
| Runtime dependency | `serde_json` (bench/CLI JSON) | See [THIRD-PARTY.md](./THIRD-PARTY.md) |
| Test corpus | Self-developed Track T (MIT) | Cases + goldens recorded by `adytum oracle record` |

Exact dependency versions are in `Cargo.lock`; licence inventory is in [THIRD-PARTY.md](./THIRD-PARTY.md).

## 7. Installation and Deployment

Requirements: Rust 1.85+ (stable), `cargo`, and `git`. No system library is required: HDF5 for `.mat` v7.3 is the pure-Rust `hdf5-pure`.

```sh
git clone https://github.com/ntars/adytum.git
cd adytum
cargo build --release --locked
./target/release/adytum --version
```

Expected output: `adytum 1.0.0`. To install the binary and the standard library under a prefix without root:

```sh
bash scripts/install.sh --prefix "$HOME/.local"
"$HOME/.local/bin/adytum" --version
```

Upgrade with `git pull && cargo build --release --locked`; remove with `cargo clean` and delete the clone. Prebuilt binaries for Linux, macOS and Windows are attached to each [GitHub Release](https://github.com/ntars/adytum/releases).

## 8. Quick Start

```sh
cargo run --release -p adytum-cli -- bench --suite smoke --json
```

Expected output (one JSON line, fields abridged):

```text
{"schema":"adytum.bench/v1","suite":"smoke","cases":[{"name":"...","passed":true}],"metrics":[...]}
```

## 9. Configuration

Behaviour is selected by CLI arguments and `ADYTUM_PATH` (add-path search directories); `--json` switches report output to machine-readable JSON. Unknown flags exit with code `2`.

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
crates/            17 workspace crates (core, syntax, ir, vm, builtins, linalg, mat, mat73, mlx, formats, lsp, ffi, jit, wasm, capi, bench, cli)
docs/              architecture, API, compatibility, naming, release, ADRs
bench/             benchmark harness documentation and records
corpus/            input corpus manifest and hashes
.github/           CI workflow, issue and PR templates, CODEOWNERS
CHANGELOG.md       user-visible changes
```

## 12. Performance

Measured on 2026-12-19 (`bench/README.md`): the `smoke` suite passes **13 / 13** cases. This is a correctness harness, not a performance claim; latency and throughput numbers will be recorded per milestone with machine details in `bench/README.md`.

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

- Status is **1.0.0**: evaluation, Track T, `.mat`/`.mlx`, C ABI and WASM bindings exist; the remaining gaps are tracked in the checklist and `docs/compat.md` (classdef edge semantics, table/string function breadth, GPU backend).
- Syntax support covers the subset recorded in `CHANGELOG.md`; unsupported syntax returns `A1xx`/`A2xx` diagnostics or exits `1`.
- No language compatibility is claimed beyond the cases listed in `docs/compat.md`.

## 16. Changelog

See [CHANGELOG.md](./CHANGELOG.md). Versions follow Semantic Versioning; tags carry no `v` prefix; pre-release tags such as `1.0.0-alpha.2` are annotated.

## 17. Future Roadmap

> Items below are plans, not commitments.

| Milestone | Scope | Status |
| --- | --- | --- |
| M1 | Lexer/parser, `.m` syntax corpus, `parse` report | Done |
| M2 | Value model, bytecode VM, `run` / `eval` / `repl` | Done |
| M3 | Built-ins and self-developed Track T golden suite | Done |
| M4 | Linear algebra and array kernels | Done |
| M5 | Copy-on-write kernels, optional Cranelift JIT, benchmark gates | Done (scalar JIT: branches, while, for-range) |
| M6+ | `.mat` v5/v6/v7.3, `.mlx`, C ABI, WASM REPL, classdef/string/table basics | In progress |

## 18. Contributing

Development setup, branch model, commit message rules (Conventional Commits) and pull-request requirements are in [CONTRIBUTING.md](./CONTRIBUTING.md). Community expectations are in [CODE_OF_CONDUCT.md](./CODE_OF_CONDUCT.md); issues use the templates under `.github/ISSUE_TEMPLATE/`.

## 19. License

Copyright © 2026 Adytum contributors. Licensed under MIT (SPDX: `MIT`). The full text is in [LICENSE](./LICENSE). Adytum is not affiliated with or endorsed by MathWorks.

## 20. THIRD-PARTY.md Compliance Statement

Third-party dependencies and their licences are listed in [THIRD-PARTY.md](./THIRD-PARTY.md); corpus origin is declared in [corpus/sources.json](./corpus/sources.json), and the cleanroom/provenance statement is in [docs/provenance.md](./docs/provenance.md) (enforced by `scripts/cleanroom_check.sh`).

## Related Files

- [README.zh-CN.md](./README.zh-CN.md) — Simplified Chinese edition
- [docs/architecture.md](./docs/architecture.md) — architecture and crate boundaries
- [docs/api.md](./docs/api.md) — API and CLI reference
- [docs/compat.md](./docs/compat.md) — tested compatibility record
- [docs/naming.md](./docs/naming.md) · [docs/release.md](./docs/release.md)
- [docs/usability.md](./docs/usability.md) — usability ledger and acceptance checks
- [docs/provenance.md](./docs/provenance.md) — provenance and cleanroom statement
- [docs/quickstart.md](./docs/quickstart.md) · [docs/manual/00-install.md](./docs/manual/00-install.md) — quick start and manual chapters
- [docs/embedding.md](./docs/embedding.md) · [docs/packages.md](./docs/packages.md) — embedding (C/Python/Rust, `calllib`) and `adytum pkg`
- [docs/formats-matrix.md](./docs/formats-matrix.md) · [docs/coverage-matrix.md](./docs/coverage-matrix.md) — format capability and 500-function coverage
- [docs/testing.md](./docs/testing.md) · [docs/faq.md](./docs/faq.md) — test/coverage gates and FAQ
- [CONTRIBUTING.md](./CONTRIBUTING.md) · [SECURITY.md](./SECURITY.md) · [CODE_OF_CONDUCT.md](./CODE_OF_CONDUCT.md)
