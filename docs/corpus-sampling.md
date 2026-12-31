# Self-Developed Corpus (自研语料)

All corpus cases, golden values, manifests and sampling documentation in this
repository are self-authored (MIT). No external runtime is used as an oracle,
and no third-party test suite or code corpus is copied, sampled or vendored.

## Track T

- 11 suites: `core` (89), `builtins` (72), `linalg` (48), `program` (6),
  `sparse` (12), `lang` (29), `toolbox` (24), `io` (17), `table` (6)
  — 853 cases and 853 goldens.
- Cases live in `corpus/cases/<suite>/*.m`; expected values live in
  `corpus/golden/<suite>/*.json`.
- Goldens are recorded by `adytum oracle record --suite <suite>` (optional
  `python3 scripts/generate_golden.py`) — the self-developed engine itself is
  the reference implementation. `corpus/oracle.json` locks the self-developed
  identity (`adytum 1.0.0`, `"platform": "self-authored"`).
- `scripts/golden_gate.py` enforces case↔golden parity, relative `case` paths
  and golden freshness against git HEAD.

## Syntax corpus

- `corpus/syntax/` and `corpus/syntax-errors/` are hand-written parse cases
  (valid and invalid) matched by `adytum-syntax` tests (`tests/corpus.rs`),
  with AST snapshot goldens in `corpus/syntax/golden/`. They live outside
  `corpus/cases/` because they are parse-only: `adytum oracle run` covers
  the executed Track T suites only.
- `corpus/manifest.json` records SHA-256, license (`MIT`) and origin
  (`self-authored`) for every case file.

## Sampling and benchmarking

- No foreign corpus sampling is performed. Compatibility and performance
  evidence comes from the self-developed corpus, the `adytum bench` suites
  (smoke/perf) and the clean-clone acceptance in `docs/acceptance.md`.
