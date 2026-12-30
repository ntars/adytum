# Provenance and Cleanroom Statement

Adytum is an independently authored, MIT-licensed `.m` runtime. This file records
where every class of asset in the repository comes from and the boundary that
keeps the project clean with respect to MATLAB® (a registered trademark of
MathWorks) and other third-party projects.

The executable specification of this statement is `scripts/cleanroom_check.sh`
(run in CI). A failure of that script is a merge blocker.

## 1. What is in the repository

| Asset class | Origin | License / boundary |
|---|---|---|
| Rust source (`crates/`, `src/`) | Written by Adytum contributors | MIT (`LICENSE`) |
| `.m` standard library (`stdlib/`) | Written by Adytum contributors from public mathematical definitions | MIT |
| Corpus (`corpus/cases/**`) and golden values (`corpus/golden/**`) | Authored and recorded inside this repository with `adytum oracle record` | MIT; no external runtime, test suite or corpus is used as an oracle |
| Corpus generators (`scripts/generate_golden.py`, `scripts/oracle*.m`) | Written for Adytum | MIT |
| Documentation (`docs/`, `README*.md`, `CHANGELOG.md`) | Written by contributors | MIT; no MathWorks help text, examples or screenshots are copied |
| Third-party Rust crates | Upstream crates.io releases | Only permissive licenses listed in `deny.toml` and `THIRD-PARTY.md` (no GPL/LGPL/AGPL/BSL/SSPL) |
| `.mat` / `.mat` v7.3 / `.mlx` readers and writers | Self-developed pure-Rust parsers (`adytum-mat`, `adytum-mat73`, `adytum-mlx`) based on publicly observable file-format behaviour | MIT; no MathWorks code, data or binaries are linked, vendored or redistributed |

## 1.1 Fonts

No font files are bundled or distributed with Adytum. Chart text rendering reads a
user system font at runtime (TrueType `glyf` outlines) through a self-written
parser and scanline rasterizer (`crates/adytum-builtins/src/font.rs`); the built-in
8x8 ASCII dot-matrix font (`FONT8X8` in `graphics.rs`) is self-authored for this
project. When no system font is available the renderer draws placeholder boxes and
emits a one-shot `Adytum:NoCJKFont` warning (it never silently drops text).
PDF and EPS output converts non-ASCII strings to vector outlines (quadratic glyph
contours become cubic Beziers), while SVG keeps `<text>` elements with a generic
CJK `font-family` fallback list; no font data is embedded.

There is no vendored third-party source and no third-party corpus in the
tree.

## 2. Compatibility target: semantics, not source

Adytum targets the observable behaviour of the MATLAB language. "MATLAB" is
used in documentation and comments as a descriptive compatibility reference
only; MathWorks does not sponsor, endorse or support this project and has no
affiliation with it. Compatibility claims are backed only by this
repository's own corpus and recorded golden values — never by an external
runtime's output.

## 3. Reverse-engineering boundary

Black-box format observation is allowed where the file format is needed for
interoperability (`.mat`, `.mlx`, `.fig`, `.slx`, `.p`): inspect the bytes of
files you have, document the observed layout in your own words, and implement
a parser or extractor from that description. The implementation must be 100%
self-authored. Do not copy, decompile, link, or redistribute MathWorks
binaries, toolboxes, help text, fonts, examples or data, and do not include
license-circumvention code. See `docs/reverse-formats.md` for the format-by-
format notes.

## 4. Third-party dependencies

Every direct and transitive crate must be on the allowlist in `deny.toml`.
The same change that adds a crate must update `THIRD-PARTY.md`. The
authoritative check is `cargo deny check` (`cargo deny --offline check` works
from a warm cache); `scripts/cleanroom_check.sh` verifies the allowlist file
itself rejects copyleft licenses.

## 5. Rules for contributors

1. If you are not sure whether a piece of code, corpus case, sample file or
   text is self-authored, keep it in an isolated scratch directory outside
   the repository until you can record its source here. Uncertain provenance
   does not enter the tree.
2. Corpus cases and golden values are recorded only from Adytum itself
   (`adytum oracle record`); do not import expected values from another
   runtime, book, or test suite.
3. Do not add a fixture or sample containing MathWorks-shipped content.
   Generate small samples with Adytum's own writers or a script you author.
4. Keep the trademark notice in `README.md` and `README.zh-CN.md`.

## 6. Verification

```sh
bash scripts/cleanroom_check.sh     # exits 0 when clean
cargo deny check                    # license/advisory gate
```
