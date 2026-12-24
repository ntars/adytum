# Third-Party Software

Adytum is MIT-licensed. Every third-party dependency must be on the allowlist
in `deny.toml`; copyleft, BSL and SSPL licenses are rejected.

## Direct dependencies

| Crate | Version | License | Used by | Purpose |
|---|---|---|---|---|
| `serde_json` | 1.0.x | MIT OR Apache-2.0 | `adytum-bench`, `adytum-cli` | Serialize `adytum.bench/v1` and `adytum.parse/v1` JSON reports |
| `regex` | 1.x | MIT OR Apache-2.0 | `adytum-builtins` | `regexp` / `regexpi` / `regexprep` builtins |

## Transitive dependencies

| Crate | License | Used by | Purpose |
|---|---|---|---|
| `itoa` | MIT OR Apache-2.0 | `serde_json` | Integer formatting |
| `memchr` | Unlicense OR MIT | `serde_json` | Byte search |
| `ryu` | Apache-2.0 OR BSL-1.0 | `serde_json` | Float formatting |
| `serde` | MIT OR Apache-2.0 | `serde_json` | Serialization traits |
| `serde_core` | MIT OR Apache-2.0 | `serde` | Serialization traits core |
| `zmij` | MIT | `serde_json` | Float formatting |

The authoritative list is produced by `cargo tree` and checked in CI with
`cargo deny check licenses`. Any newly added crate must be added to this table
in the same pull request.

## Corpus origin (self-developed)

All corpus cases, golden values and generators are authored in this repository
under MIT (`corpus/sources.json`). No external oracle runtime, third-party test
suite or foreign corpus is used, linked or distributed.

## No third-party code

No third-party source code is vendored in this repository. All `.m` corpus
cases are written by Adytum contributors and released under MIT.

## M4/M5/M6 dependency additions

All are on the `deny.toml` allowlist; `cargo deny check licenses/bans/sources`
passes.

### Cranelift JIT stack (used by `adytum-jit`)

| Crate family | License | Purpose |
|---|---|---|
| `cranelift`, `cranelift-jit`, `cranelift-module`, `cranelift-native`, `cranelift-codegen` (+ `-meta`, `-shared`, `-entity`, `-frontend`, `-isle`, `-bforest`, `-bitset`, `-control`, `-srcgen`), `cranelift-assembler-x64` (+ `-meta`), `regalloc2` | Apache-2.0 WITH LLVM-exception | code generation and register allocation for the optional JIT |
| `target-lexicon`, `gimli`, `object`, `wasmtime-*`-free helpers, `anyhow`, `bitflags`, `log`, `memmap2`, `libm`, `region`, `rustc-hash`, `hashbrown`, `indexmap`, `equivalent`, `foldhash`, `heck`, `libc`, `mach2`, `allocator-api2`, `bumpalo`, `simd-adler32`, `arbitrary` | MIT / Apache-2.0 / Zlib / BSD-2-Clause / MIT (individually dual-licensed) | supporting crates pulled in by Cranelift |

### `.mat` zlib decoding (used by `adytum-mat`)

| Crate | License | Purpose |
|---|---|---|
| `flate2` (features `rust_backend`) | MIT OR Apache-2.0 | inflate for `miCOMPRESSED` MAT elements |
| `miniz_oxide`, `adler2`, `simd-adler32`, `crc32fast`, `cfg-if` | MIT / Zlib / 0BSD / Apache-2.0 (dual/triple-licensed) | pure-Rust deflate backend of `flate2` |

`cargo deny check` is the authoritative allowlist check; the exact versions
are pinned by `Cargo.lock`. Any further dependency must update this file and
pass the allowlist in the same change.

## M6+ dependency additions (2026-12-21)

All pass `cargo deny check` against the allowlist in `deny.toml`.

### MAT v7.3 (`adytum-mat73`)

| Crate | License | Purpose |
|---|---|---|
| `hdf5-pure` (and its `hdf5-pure-*` support crates) | MIT OR Apache-2.0 | pure-Rust HDF5 container, no C library |

### MAT compressed writing / `.mlx` (`adytum-mat`, `adytum-mlx`)

| Crate | License | Purpose |
|---|---|---|
| `zip` | MIT | OPC zip container for `.mlx` |
| `zopfli` | Apache-2.0 | deflate encoder used by `zip` |
| `flate2` (+ `miniz_oxide`, `crc32fast`, `adler2`, `simd-adler32`, `cfg-if`) | MIT OR Apache-2.0 / MIT OR Zlib / 0BSD / MIT | zlib for `miCOMPRESSED` |

### WASM REPL (`adytum-wasm`)

| Crate | License | Purpose |
|---|---|---|
| `wasm-bindgen` | MIT OR Apache-2.0 | JS bindings for the browser REPL |

The authoritative list is produced by `cargo tree` / `cargo metadata` and
checked in CI with `cargo deny check licenses`. Any newly added crate must be
added here in the same pull request.
