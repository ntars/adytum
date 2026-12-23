# External Corpus Sampling (parse-only)

`scripts/corpus_sample.py` measures parse compatibility against external `.m`
files without copying any third-party source into the repository. Aggregated
counts are stored in `docs/corpus-sampling.json`.

## Method

1. Deterministic random sample (`--seed 20261223`, `--sample 150`) of Octave
   11.3.0's built-in `.m` files (1051 files under
   `/opt/homebrew/Cellar/octave/11.3.0_1/share/octave/11.3.0/m`).
2. In-memory normalisation of Octave-only syntax to MATLAB syntax:
   - `#` comments → `%` comments; `!` → `~` (outside string literals);
   - `endif`/`endfor`/`endwhile`/`endfunction`/`endswitch`/`end_try_catch` → `end`.
3. `adytum parse <temp.m> --json` on each normalised file (parse-only; no code
   execution), recording `ast_ok` and the first diagnostic code.

## Result (2026-12-23)

| Metric | Value |
|---|---|
| Total Octave `.m` files | 1051 |
| Sample size | 150 |
| Parsed cleanly | 80 / 150 (**53.3%**) |
| Most common diagnostics | A208 (28), A201 (13), A203 (13), A204 (12), A207 (3), A101 (1) |

Typical remaining causes: Octave default parameter values `function f(x=1)`,
`switch`/`case` in function bodies, `unwind_protect` and GNU-specific syntax.
The Adytum Track T corpus (`corpus/cases/`, 314 entries, MIT self-authored) is
the execution oracle; this sampling is a parse-compatibility indicator only.
