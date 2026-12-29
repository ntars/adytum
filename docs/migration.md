# Migrating from MATLAB / Octave

## Checklist

- Run `python3 scripts/migrate_m.py <path>` to scan `.m` files for
  incompatibilities (function coverage, syntax constructs).
- Check `docs/compat.md` for deliberate differences; `docs/api-reference.md`
  for available functions; `docs/api-reference.md` for generated API lists.
- Verify results with self-authored golden tests (`adytum oracle run`).

## Common differences

- `load(file)`: Adytum always assigns variables (documented difference).
- `help` reads `.m` signatures and leading `%` comments.
- `datetime` is a struct with `Year/Month/Day/Hour/Minute/Second/TimeZone`.
- `.slx` / `.mlx` / `.fig` / `.p` are file-level inspected only.
- `#` comments are not accepted.

## Scripts

- `scripts/migrate_m.py` reports extension usage, `eval`/`feval`, `global`,
  `keyboard` and other constructs worth reviewing.

## Mapping table (MATLAB → Adytum)

| MATLAB usage | Adytum | Notes |
|---|---|---|
| `A(2, :) = []` (delete row) | supported | same semantics |
| `x(end+1) = v` | supported | fast path for 1-D |
| `struct('a', 1)` | supported | struct arrays supported |
| `containers.Map` | supported (`stdlib/+containers/Map.m`) | `Count`/`isKey` methods |
| `dictionary()` | supported (MB2-02) | `keys`/`values`/`isKey`/`lookup`/`remove`/`numEntries` |
| `timetable(...)` | minimal struct (`Time`, `Data`) | `retime` nearest, `synchronize`, `ttsort` |
| `datetime(2026,1,31)` | `datetime('2026-01-31')` | string or serial input |
| `caldays(n)` / `datetime + caldays` | supported | month clamp to end of month |
| `nargout` / `nargin` | supported | frame locals |
| `isobject` / `ishandle` / `isgraphics` | supported | classdef objects / figure handles |
| `readcell(file)` | supported (numeric cells via xlsxread) | first sheet |
| `sheetnames(file)` | supported | reads `xl/workbook.xml` |
| `inputParser` | supported (`addRequired`/`addOptional`/`addParameter`/`parse`) | `Results`, `UsingDefaults` |
| `print(gcf, 'out.eps', '-deps')` | supported | EPS first line `%!PS-Adobe-3.0 EPSF-3.0` |
| `exportgraphics(gcf, 'out.png')` | supported (alias of saveas) | png/svg/pdf/eps |
| `parfor k = 1:n` | sequential | `maxNumCompThreads()` = 1 (ADR 0017) |
| `gpuArray(x)` / `gather(x)` | identity (CPU simulation) | `gpuDeviceCount()` = 0 (ADR 0015) |
| `figure('Visible','on')` | headless (`Visible` accepted) | use `saveas`/`print` (ADR 0016) |
| `.mlx` live script | `adytum formats extract` (file-level) | no execution of live scripts |
| `.xls` (legacy binary) | unsupported | use `.xlsx` |
| `matlab -batch "…"` | `adytum eval "…"` / `adytum run` | no GUI |
| `evalin` / `assignin` | not supported | use function arguments |
| `global x` | supported (declared globals) | `global` keyword |
| `persistent x` | supported | per-function storage |
| `#` comments | not accepted | use `%` |
| `classdef` with `events` | supported (basic) | `notify`/`addlistener` |
| `arguments` block | supported | name-value args, defaults |
| `try … catch e` | supported | `e.message` / `e.identifier` |
| `import pkg.*` | supported | package namespaces `+pkg` |
| `help fn` | supported | stdlib signature + leading `%` comments |
| `mex` / `loadlibrary` | `loadlibrary`/`calllib` (host only) | no MEX binaries |
| `matlabroot` / `userpath` | `adytum --version` / `pwd` | no runtime installer |
| `tic`/`toc`, `cputime` | supported | `tic`/`toc` |
