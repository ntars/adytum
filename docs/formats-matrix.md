# File format capability matrix

| Format | Inspect | Extract / read | Write | Render | Evidence |
|---|---|---|---|---|---|
| `.mat` v5/v6/v7 | `formats inspect` | `load` / `adytum mat ls` | `save` | — | `oracle run --suite io` |
| `.mat` v7.3 (HDF5) | `formats inspect` (detect) | `load` | `save(...,'-v7.3')` | — | `oracle run --suite io` |
| `.mlx` | `formats inspect` | `formats extract` (code.m/outputs.json/images) + `adytum mlx extract` | `adytum mlx pack` | — | `oracle run --suite formats` |
| `.fig` | `formats inspect` (children) | `formats extract` (figure.json) + `fig_lines` | — | `formats render` → SVG/PNG | `oracle run --suite formats` |
| `.slx` | `formats inspect` | `formats extract` (model.json blocks/lines) | — | — | `oracle run --suite formats` |
| `.p` | `formats inspect` (p_meta: header/magic/words) | `formats extract` (p-meta.json) | — | — | `oracle run --suite formats` |
| `.mlapp` / `.app` | `formats inspect` (entries) | `formats extract` (entries.json) | — | — | `oracle run --suite formats` |
| `.sldd` | `formats inspect` | `formats extract` (entries.json) | — | — | `oracle run --suite formats` |
| `.xlsx` | — | `xlsxread` / `readmatrix` / `readtable` (single sheet numeric) | `xlsxwrite` / `writematrix` / `writetable` | — | `oracle run --suite io` |
| `.csv` / `.tsv` | — | `readmatrix` / `readtable` | `writematrix` / `writetable` | — | `oracle run --suite io` |
| `.json` | — | `jsondecode` | `jsonencode` | — | `oracle run --suite builtins` |

Notes: `adytum formats inspect <file>` prints a JSON description;
`inspect/extract/render` fail with `Adytum:FormatError` on unknown or corrupt
containers. `.slx` is file-level only (no Simulink semantics, see
`docs/compat.md`). Status values mirror `docs/reverse-formats.md`.
