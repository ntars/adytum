# Adytum

**Repository Description**: A self-developed .m runtime in Rust aligned with MATLAB's observable behavior (black-box target, not a clone): MIT, single binary, self-authored golden corpus — 1.0.0 preview, not production-ready | 自主研制的 Rust .m 运行时，以 MATLAB 外部行为为对标（黑盒对齐，非克隆/逆向）：MIT 许可、单一二进制、全自研语料与黄金值，1.0.0 预览版，未达生产可用

**Topics**: `cli` · `golden-corpus` · `interpreter` · `linear-algebra` · `matlab` · `matlab-alternative` · `mit-license` · `numerical-computing` · `runtime` · `rust` · `scientific-computing`

**A self-developed `.m` runtime in Rust, aligned with MATLAB's observable behavior: MIT, single binary, self-authored corpus and goldens.**

**English** | [简体中文](./README.zh-CN.md)

Status: `1.0.0` **preview** (17 crates: lexer/parser, bytecode VM, builtins, linear algebra, optional Cranelift JIT, Track T corpus, `.mat`/`.mlx`, C ABI, WASM REPL) · Maintained: active · License: MIT · **Independent behavior review 2026-12-30: not yet usable as a drop-in `.m` runtime, not production-ready** (see §2.1).

---

## 1. Project Name and Positioning

**Adytum (洞渊)** is a self-contained `.m` runtime — lexer, parser, bytecode VM and linear-algebra kernels in one repository and one binary, with no MATLAB licence, no GPL code and no Python dependency.

- Written for engineers who need to run or embed `.m` code without a MATLAB licence.
- MIT-licensed so it can be embedded in closed-source hosts.
- `docs/compat.md` is the single record of what has been tested; `docs/acceptance.md` records acceptance evidence and known defects.

**Alignment stance**: "aligned with MATLAB" means **observable behavior** — syntax and semantics, function signatures/arguments/return values, error and warning behavior, numeric tolerance, performance and user experience. It does **not** mean cloning, rewriting or reverse-engineering MATLAB: no MathWorks source code or binary is read, copied, decompiled or invoked, internal algorithms and data structures are chosen independently, and MATLAB is never used as a test oracle. File-format interoperability (`.mat`, `.mlx`, `.fig`) is implemented independently from public format specifications. Adytum is not affiliated with or endorsed by MathWorks.

## 2. Project Introduction

`.`m` language is widely used in engineering and research, yet its runtime is proprietary and licence-bound. Adytum keeps the core small and auditable: a hand-written lexer and parser, a bytecode VM, column-major arrays, and a self-developed golden test track (Track T): all cases, expected values and generators live in this repository under MIT, with no external oracle and no foreign corpus.

**Applies to**: evaluating `.m` scripts and functions, embedding `.m` evaluation in Rust or C hosts, and self-developed golden verification.
**Does not apply to**: Simulink models, proprietary toolboxes, GUI app builders. Those are out of scope.

**Strengths**: MIT throughout; single binary; self-developed corpus.
**Limits**: behavioral alignment is partial and several implemented functions are still wrong or incomplete (see §2.1 and `docs/compat.md`); no GUI figure window, no Simulink, no GPU hardware acceleration (CPU simulation only, [ADR 0015](./docs/adr/0015-gpu-backend-1x-decision.md)); golden values are a mix of analytic values and self-recorded outputs — self-recorded goldens are being replaced with closed-form/constructed truth where it exists.

### 2.1 Independent behavior review (2026-12-30)

An independent review ran 18 black-box probes against a release build (all commands reproducible, recorded in `docs/acceptance.md`). The automated gates (`make ci`, 695 goldens, `scripts/usability_gate.sh`) were green at the same time — they do not cover the issues below.

**Verdict: cannot yet be used as a drop-in `.m` runtime; does not yet match MATLAB behavior; not production-ready.**

| Area | Observed |
| --- | --- |
| General eigenvalues `eig` | wrong values accepted via a silent fallback; `roots`, `sqrtm` inherit the error; failures should raise an explicit error instead |
| Complex reductions | `sum`/`mean` and friends do not handle complex inputs |
| `fft` | returns a row for a column input; non-power-of-two sizes use an O(n²) fallback |
| `table` | constructor dialect differs from standard syntax; `readtable` sizing/properties incomplete |
| `containers.Map` | `isKey`/`keys`/`values` resolve to shadowing helpers instead of the Map object |
| Optimization / stats | `fzero` only 2-argument; `fsolve` coarse finite differences; `linprog`/`quadprog`/`fmincon`/`anova1`/`anova2` reduced algorithms or wrong statistics |
| Missing functions | `optimset`, `optimoptions`, `set`/`get`, `text`/`line`/`fplot`, `textscan`, `system`, `lastwarn`, `isprop`, `getframe`, … |
| Plot export | PNG export has no text (title/labels/legend/ticks); PDF replaces CJK with `?`; `imagesc` is not a heatmap; `LineStyle`/`LineWidth` ignored |
| Performance reporting | `bench` measures an internal capture path (≈7 ms for 1e7 loop); user path `adytum run` takes ≈4 s for the same loop |
| `parfor` | sequential only |
| OOP | handle default properties, some inheritance and multi-output method cases wrong or unsupported |

The defect list, acceptance criteria and per-item fix cards are tracked in `docs/acceptance.md` and `docs/compat.md`; each item is closed only when a black-box probe turns green and a regression test guards it.

## 3. Core Features

| Feature | Trigger | Result |
| --- | --- | --- |
| Version / help contract | `adytum --version`, `adytum --help` | Prints `adytum <version>` and command help; exit code 0 |
| Smoke benchmark | `adytum bench --suite smoke --json` | One-line `adytum.bench/v1` JSON report with machine info and case results (harness path, not user-path performance) |
| Parse `.m` input | `adytum parse <file.m> [--json]` | `adytum.parse/v1` report with diagnostics (`A1xx`/`A2xx`) |
| Check `.m` input | `adytum check <file.m>` | Parse diagnostics without running code |
| Evaluate `.m` | `adytum run <file.m>` / `adytum eval "<code>"` / `adytum repl` | Executes scripts and function files on the bytecode VM |
| Golden suite | `adytum oracle run --suite <core\|builtins\|linalg\|program\|sparse\|lang\|toolbox\|toolbox2\|io\|table\|formats\|plot\|gpu> --json` | Track T compares against committed self-authored goldens and reports per-case equality |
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
| Semantics checked by golden suite | Track T cases compare value, class, size, error behaviour and displayed text against committed goldens; analytic truth is required where a closed form exists |
| Column-major value model | `adytum-core` defines `Dims` and the column-major `NumericArray` |

## 5. Design Details and Engineering Trade-offs

- **Bytecode VM first, JIT later** ([ADR 0003](./docs/adr/0003-bytecode-vm-first.md)): faster to reach semantic coverage; an optional Cranelift JIT is a later performance step.
- **Column-major values** ([ADR 0004](./docs/adr/0004-column-major-values.md)): column-major storage keeps `size`/indexing rules and linear-algebra kernels natural for `.m` code.
- **Rust** ([ADR 0001](./docs/adr/0001-rust.md)): memory safety without a GC and a clean C ABI for embedding.
- **MIT** ([ADR 0002](./docs/adr/0002-mit-license.md)): embedding in closed-source hosts is the point; copyleft sources are not linked.
- **Self-developed corpus only**: cases, goldens, generators and documentation are authored in this repository under MIT; no foreign corpus, external oracle or third-party test suite is used for acceptance.
- **Behavior alignment, not cloning**: targets come from public language documentation and mathematical definitions; MATLAB itself is never executed as an oracle.

## 6. Tech Stack and Dependency List

| Layer | Choice | Constraint |
| --- | --- | --- |
| Language | Rust | Edition 2024, MSRV 1.85 (`Cargo.toml`) |
| Build | Cargo workspace, resolver 3 | `cargo build --release` |
| Lint / policy | `rustfmt`, `clippy -D warnings`, `cargo-deny` | `Makefile`, `clippy.toml`, `deny.toml` |
| Runtime dependency | `serde_json` (bench/CLI JSON) | See [THIRD-PARTY.md](./THIRD-PARTY.md) |
| Test corpus | Self-developed Track T (MIT) | Cases + goldens in `corpus/`; new goldens require analytic/constructed truth where available |

Exact dependency versions are in `Cargo.lock`; licence inventory is in [THIRD-PARTY.md](./THIRD-PARTY.md).

## 7. Installation and Deployment

Requirements: Rust 1.85+ (stable), `cargo`, and `git`. No system library is required: `.mat` v7.3 support uses the pure-Rust `hdf5-pure`.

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

Upgrade with `git pull && cargo build --release --locked`; remove with `cargo clean` and delete the clone. A release workflow builds Linux, macOS and Windows artifacts, but **no git tag or GitHub Release is currently published** — build from source.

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
| `adytum-core` | `Dims`, column-major `NumericArray`, shared `AdytumError`, tables |
| `adytum-syntax` | Lexer, parser, AST, diagnostics (`A1xx`/`A2xx`) |
| `adytum-ir` | Lowering and intermediate representation consumed by the VM |
| `adytum-vm` | Bytecode virtual machine and value model |
| `adytum-builtins` | Built-in functions and constants |
| `adytum-linalg` | Matrix and linear-algebra kernels |
| `adytum-mat` / `adytum-mat73` | `.mat` v5/v6/v7 and v7.3 (HDF5) formats |
| `adytum-mlx` / `adytum-formats` | `.mlx` and container inspection formats |
| `adytum-lsp` | Language server |
| `adytum-ffi` / `adytum-capi` | FFI layer and C ABI (`libadytum`) |
| `adytum-jit` | Optional Cranelift JIT |
| `adytum-wasm` | WASM REPL bindings |
| `adytum-bench` | Benchmark harness (`adytum.bench/v1`) |
| `adytum-cli` | `adytum` binary and integration tests |

## 11. Directory Structure

```text
crates/            17 workspace crates (core, syntax, ir, vm, builtins, linalg, mat, mat73, mlx, formats, lsp, ffi, jit, wasm, capi, bench, cli)
docs/              architecture, API, compatibility, acceptance, naming, release, ADRs
stdlib/            self-developed `.m` standard library and toolbox functions
bench/             benchmark harness documentation and records
corpus/            input corpus, cases and committed goldens
scripts/           gates (usability_gate.sh, verify_claims.sh, cleanroom_check.sh, …)
.github/           CI workflow, issue and PR templates, CODEOWNERS
CHANGELOG.md       user-visible changes
```

## 12. Performance

Measured on 2026-12-19: the `smoke` suite passes **13 / 13** cases (correctness harness, not a performance claim).

Benchmark caveat (2026-12-30 review): `adytum bench --suite perf --json` timings come from an internal capture path, not from executing a user script. For the same 1e7-iteration scalar loop, `adytum run script.m` takes about **4.0 s** wall clock on Apple Silicon (release build), versus ~7 ms reported by `bench`. Numbers in `docs/usability.md` are regression baselines for the capture path only and must not be read as user-path performance.

## 13. Security and Privacy

Adytum runs entirely locally: it does not open network connections, collect telemetry or upload files. The parser and VM are written in safe Rust (`unsafe_code = "forbid"` in the workspace). Report vulnerabilities privately through GitHub Security Advisories as described in [SECURITY.md](./SECURITY.md).

## 14. Compatibility

| Platform | Status |
| --- | --- |
| Linux x86_64 / aarch64 | Built and tested in CI |
| macOS x86_64 / aarch64 | Built and tested in CI |
| Windows x86_64 | Built and tested in CI |

Not supported: 32-bit targets, big-endian targets, GPUs, and MATLAB proprietary toolboxes. Behavioural alignment with `.m` files is tracked item by item in [docs/compat.md](./docs/compat.md) and [docs/acceptance.md](./docs/acceptance.md).

## 15. Known Issues and Limitations

- Status is **1.0.0 preview**: evaluation, Track T, `.mat`/`.mlx`, C ABI and WASM bindings exist, but the 2026-12-30 review documents defects that block real use (see §2.1): `eig`/`roots`/`sqrtm` accuracy, complex reductions, `fft` shape and speed, `table` syntax, `containers.Map` shadowing, missing math/plot/utility functions, PNG/PDF text export, `parfor` sequential only, `bench` measuring the wrong path.
- Syntax support covers the subset recorded in `CHANGELOG.md`; unsupported syntax returns `A1xx`/`A2xx` diagnostics or exits `1`.
- No general compatibility is claimed beyond the behaviors listed as verified in `docs/compat.md`.

## 16. Changelog

See [CHANGELOG.md](./CHANGELOG.md). Versions follow Semantic Versioning; tags carry no `v` prefix.

## 17. Future Roadmap

> Items below are plans, not commitments.

| Milestone | Scope | Status |
| --- | --- | --- |
| M1 | Lexer/parser, `.m` syntax corpus, `parse` report | Implemented, gated (behavior gaps tracked in `docs/acceptance.md`) |
| M2 | Value model, bytecode VM, `run` / `eval` / `repl` | Implemented, gated (behavior gaps tracked) |
| M3 | Built-ins and self-developed Track T golden suite | Implemented, gated (goldens being upgraded to analytic truth) |
| M4 | Linear algebra and array kernels | Implemented, gated (accuracy defects under fix) |
| M5 | Copy-on-write kernels, optional Cranelift JIT, benchmark gates | Partial — JIT is wired only where the internal capture path is used; `adytum run` does not use it yet |
| M6+ | `.mat` v5/v6/v7.3, `.mlx`, C ABI, WASM REPL, classdef/string/table | Partial — coverage broad, behavior defects open |
| Next | Close the 2026-12-30 review defect list: numerical correctness, table/Map/string semantics, plotting export with CJK text, user-path performance, honest benchmarks | In progress |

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
- [docs/compat.md](./docs/compat.md) — tested behavior record
- [docs/acceptance.md](./docs/acceptance.md) — acceptance evidence and 2026-12-30 review
- [docs/naming.md](./docs/naming.md) · [docs/release.md](./docs/release.md)
- [docs/usability.md](./docs/usability.md) — usability ledger and acceptance checks
- [docs/provenance.md](./docs/provenance.md) — provenance and cleanroom statement
- [docs/quickstart.md](./docs/quickstart.md) · [docs/manual/00-install.md](./docs/manual/00-install.md) — quick start and manual chapters
- [docs/embedding.md](./docs/embedding.md) · [docs/packages.md](./docs/packages.md) — embedding (C/Python/Rust, `calllib`) and `adytum pkg`
- [docs/formats-matrix.md](./docs/formats-matrix.md) · [docs/coverage-matrix.md](./docs/coverage-matrix.md) — format capability and function coverage
- [docs/testing.md](./docs/testing.md) · [docs/faq.md](./docs/faq.md) — test/coverage gates and FAQ
- [CONTRIBUTING.md](./CONTRIBUTING.md) · [SECURITY.md](./SECURITY.md) · [CODE_OF_CONDUCT.md](./CODE_OF_CONDUCT.md)

### 2.1 update (2026-12-31 R3 review)

R3-01…R3-12 closed: datetime numeric/datestr/datevec, table row delete + sortrows, complex sort/unique, string/sscanf/str2num/int2str/num2str, cell2mat panic removal + panic scan, missing elementary/special/linalg functions (hess/schur/eig(A,B)/N-D permute/interp3), legend color/imagesc ticks/polar/image/fill3/meshz, warning on/off/query, CLI help/doc path, eval statement-level JIT (1e6 loop ~5 ms) and misc functions. Still 1.0.0 preview; see docs/acceptance.md R3-13 and docs/compat.md for remaining limits.
