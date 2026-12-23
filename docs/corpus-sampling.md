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
| Parsed cleanly | 90 / 150 (**60.0%**) |
| Most common diagnostics | A201 (20), A204 (18), A203 (16), A207 (3), A101 (2), A202 (1) |

Default parameter values (`function f(x=1)`) are now supported natively and
improved the parse rate from 53.3% to 60.0%. Typical remaining causes are
Octave `switch`/`case` in function bodies, `unwind_protect` and GNU-specific
syntax.
The Adytum Track T corpus (`corpus/cases/`, 314 entries, MIT self-authored) is
the execution oracle; this sampling is a parse-compatibility indicator only.


## Public BSD toolbox parse sample (2026-12-23)

`matlab2tikz` (BSD-2-Clause, fetched to a temp directory only; 65 `.m` files)
was parsed unmodified with `adytum parse --json`: **65/65 = 100%** after
fixing dotted keyword fields (`s.function`) and catch-less `try ... end`
(Octave syntax). No third-party sources are stored in this repository.


Execution sample (same BSD-2 matlab2tikz copy, temp dir only):
`m2tstrjoin({'a','b','c'}, '-')` -> `a-b-c` and `m2tstrjoin({'x'})` -> `x`,
identical to Octave. Along the way these gaps were fixed: persistent variables
start as `[]`, cell parenthesis assignment (`c(1,:) = {...}`) and deletion,
`reshape` for cell/struct/char/string/logical arrays, and a minimal `ver`.
