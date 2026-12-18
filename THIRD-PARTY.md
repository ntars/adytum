# Third-Party Software

Adytum is MIT-licensed. Every third-party dependency must be on the allowlist
in `deny.toml`; copyleft, BSL and SSPL licenses are rejected.

## Direct dependencies

| Crate | Version | License | Used by | Purpose |
|---|---|---|---|---|
| `serde_json` | 1.0.x | MIT OR Apache-2.0 | `adytum-bench`, `adytum-cli` | Serialize `adytum.bench/v1` and `adytum.parse/v1` JSON reports |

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

## External tools (not distributed)

GNU Octave is used locally as an external differential oracle. No Octave code
or test files are copied into this repository, and Octave is not linked,
bundled or required at runtime.

## No third-party code

No third-party source code is vendored in this repository. All `.m` corpus
cases are written by Adytum contributors and released under MIT.
