# MATLAB / Octave Compatibility Decisions

Every row records an observed or decided behaviour. Rows without a date are
open questions; rows marked **match** have a Track T case; rows marked
**diff** were tested and Adytum deliberately differs (reason required).

Status tags: `match` — agrees with the oracle; `diff` — deliberate difference;
`unsupported` — intentionally out of scope; `open` — not yet tested.

## Naming and identifiers

| Topic | MATLAB / Octave | Adytum | Status | Date |
|---|---|---|---|---|
| Case sensitivity | Case-sensitive identifiers | Same | match | 2026-12-19 |
| Identifier characters | Letters, digits, `_`; cannot start with a digit | Same planned | open | — |

## Literals

| Topic | MATLAB / Octave | Adytum | Status | Date |
|---|---|---|---|---|
| Underscores in numeric literals | MATLAB rejects (`1_000` is an error); Octave rejects | Not accepted; lexer rejects | open (verify vs oracle) | — |
| Double-quoted strings | MATLAB R2017a+ `string`; Octave treats `"..."` as char with escapes | M6 前按 char 处理 (decided M1) | diff (decided) | 2026-12-19 |
| `#` line comments | Octave accepts; MATLAB rejects | Not accepted: `#` is a syntax error | diff (decided) | 2026-12-19 |
| `%{ ... %}` block comments | Must occupy their own lines | Same | open | — |
| `1i` / `2.5j` imaginary literals | Accepted | Accepted in lexer | open | — |

## Operators and matrix whitespace

| Topic | MATLAB / Octave | Adytum | Status | Date |
|---|---|---|---|---|
| `-2^2` | `-4` (`^` binds tighter than unary minus) | Same planned | open | — |
| `[1 -2]` vs `[1 - 2]` | Matrix-literal whitespace is significant: first is two elements, second one | Same planned | open | — |
| `[a' b]` vs `[a ' b']` | Space before `'` changes meaning (transpose vs char start) | Same planned | open | — |

## Numeric semantics

| Topic | MATLAB / Octave | Adytum | Status | Date |
|---|---|---|---|---|
| `1/0`, `-1/0`, `0/0` | `Inf`, `-Inf`, `NaN` | Inf / -Inf / NaN | match (planned M2) | — |
| `NaN ~= NaN` | true | Same | match (planned M2) | — |
| `round` tie-breaking | Half away from zero | Same | open | — |
| `mod` vs `rem` sign | `mod(-1,3)=2`, `rem(-1,3)=-1` | Same | open | — |
| Integer arithmetic overflow | Saturates at type limits | Same | open | — |
| `0:0.1:1` element count | 11 elements, end exactly 1 | Same | open | — |
| `'` vs `.'` | Conjugate transpose vs transpose | Same | open | — |
| `end` inside index | Binds to the indexed array/dimension | Same | open | — |

## Error identifiers

| Topic | MATLAB / Octave | Adytum | Status | Date |
|---|---|---|---|---|
| Error `identifier` namespace | `MATLAB:...` / `Octave:...` | Candidate `Adytum:...`, normalized in oracle mapping | open (ADR candidate) | — |

## Unsupported by design

| Feature | Reason | Status |
|---|---|---|
| `.slx` / Simulink evaluation | Separate project (K1), not in this repository | unsupported |
| GUI / IDE | Out of scope | unsupported |
| `#` comment dialect | Avoids accepting code MATLAB rejects | diff |

## How to add a row

1. Write a minimal `.m` case under `corpus/cases/<suite>/<topic>/`.
2. Run it on the local Octave oracle and on Adytum.
3. Record the conclusion above with a date and the case path; do not copy
   documentation text from MathWorks or Octave.
