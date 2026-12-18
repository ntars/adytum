# Adytum

**Repository Description**: A MATLAB-compatible .m runtime in Rust for engineers: MIT, single binary, differential-tested against Octave | 给工程师的 Rust MATLAB 兼容运行时：运行 .m 文件、MIT 许可、单一二进制、与 Octave 逐值对拍

**Topics**: `cli` · `differential-testing` · `interpreter` · `linear-algebra` · `matlab` · `matlab-compatible` · `mit-license` · `numerical-computing` · `octave` · `runtime` · `rust` · `scientific-computing`

**MATLAB-compatible runtime in Rust: MIT, single binary, differential-tested against Octave.**

Adytum (洞渊) is a self-contained `.m` runtime — lexer, parser, bytecode VM and
linear-algebra kernels in one repository, one binary, with no MATLAB license,
no GPL code and no Python dependency. Licensed under MIT so it can be embedded
in closed-source hosts.

> Status: `1.0.0-alpha.1` (M0 skeleton). Language features land milestone by
> milestone; see [docs/compat.md](docs/compat.md) for the current, tested list.

## Quick start

```sh
cargo build --release
target/release/adytum --version
target/release/adytum bench --suite smoke --json
```

## Commands

| Command | Milestone | Purpose |
|---|---|---|
| `adytum --version` | M0 | Print `adytum <version>` |
| `adytum bench --suite smoke --json` | M0 | Emit one-line `adytum.bench/v1` report |
| `adytum parse <file.m> --json` | M1 | Parse `.m` and report diagnostics |
| `adytum run <file.m>` / `adytum eval "<code>"` | M2 | Evaluate `.m` code |
| `adytum repl` | M2 | Interactive session |
| `adytum oracle run --suite <name> --json` | M3 | Track T differential suite |

Exit codes: `0` success, `1` runtime error / not yet available, `2` usage
error, `3` validation gate failure.

## Score table

Measured on 2026-12-19 (see [bench/README.md](bench/README.md)):

| Suite | Cases passed | Pass rate | Duration |
|---|---|---|---|
| `smoke` | 6 / 6 | 1.000 | see bench/README.md |

## Design in one paragraph

Values are column-major arrays with MATLAB class rules (`double`, `logical`,
`char`, `cell`, `struct`, function handles). Semantics are pinned by Track T:
every semantic point gets a self-contained `.m` case run on GNU Octave (an
external local oracle, never linked) and on Adytum, comparing value, class,
size, error behaviour and displayed text. Performance grows in steps: bytecode
VM, copy-on-write array kernels, then an optional Cranelift JIT.

## License

MIT — see [LICENSE](LICENSE) and [THIRD-PARTY.md](THIRD-PARTY.md).
Adytum is not affiliated with or endorsed by MathWorks.
