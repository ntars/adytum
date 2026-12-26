# Builtins Coverage

Status legend: `done` = implemented and covered by tests; `oracle` = also
matched against self-developed Track T goldens; `later` = scheduled
after M4.

## Constructors and shape

| Function | Status |
|---|---|
| `zeros` `ones` `eye` `linspace` `logspace` `diag` `reshape` `repmat` | done (builtins suite + tests) |
| `magic` | self-developed golden (builtins/08 rank via magic(4); odd/doubly-even/singly-even cases) |
| `cat` `horzcat` `vertcat` | done |
| `flip` `fliplr` `flipud` `rot90` `circshift` `permute` `ipermute` `squeeze` `tril` `triu` | done (circshift oracle) |
| `meshgrid` `ndgrid` | done (2-output) |
| `rand` `randn` `randi` `rng` | done (MT19937, ADR 0008) |

## Strings and regex

| Function | Status |
|---|---|
| `regexp` `regexpi` `regexprep` | done (match/split/tokens/start/end/once) |

## Time and platform

| Function | Status |
|---|---|
| `tic` `toc` `clock` `now` `date` `etime` | done |
| `isunix` `ispc` `ismac` `computer` | done |
| `ind2sub` `sub2ind` | done |

## Queries

| Function | Status |
|---|---|
| `size` (multi-output) `numel` `length` `ndims` | done |
| `isempty` `isscalar` `isvector` `isrow` `iscolumn` | done |
| `class` `isnumeric` `isreal` `islogical` `ischar` `iscell` `isstruct` `isequal` | done |
| `isnan` `isinf` `isfinite` | done |
| `isa` | done |

## Arithmetic and math

| Function | Status |
|---|---|
| `abs sqrt exp log log2 log10 floor ceil round fix sign` | done |
| `sin cos tan asin acos atan atan2 sinh cosh tanh` | done |
| `mod rem hypot power gcd lcm factorial nchoosek primes isprime` | done |
| `erf` `erfc` `gammaln` `nthroot` `idivide` `factor` | done |
| `bsxfun` | done (singleton expansion; function handles to VM builtins supported) |
| `real imag conj angle complex` | done |
| `pi Inf inf NaN nan eps` | done (0-arg scalars) |
| `nextpow2 eps(x) bitand bitxor bitor bitshift` | done |

## Reductions, sorting and sets

| Function | Status |
|---|---|
| `sum prod cumsum` `min max mean` | oracle |
| `sort sortrows unique find` | oracle |
| `ismember setdiff union intersect any all nnz` | oracle |
| `mode std var median` | later |

## Strings

| Function | Status |
|---|---|
| `char double` `upper lower strrep strcat strtrim strsplit strjoin strfind` | oracle |
| `strcmp strcmpi strncmp strncmpi` | done |
| `mat2str num2str int2str sprintf fprintf disp` | oracle |
| `str2double str2num dec2bin bin2dec dec2hex hex2dec blanks deblank isspace isletter isdigit` | done |
| `strcat` with multiple args, `strvcat` | later |

## Cells, structs, functionals

| Function | Status |
|---|---|
| `cell num2cell cell2mat cell2struct struct2cell` | oracle |
| `struct fieldnames isfield getfield setfield rmfield orderfields` | oracle |
| `cellfun arrayfun structfun` (uniform output + `'UniformOutput', false`) | oracle |
| `deal` | done |
| `cellfun` with multiple inputs | later |

## Errors and control

| Function | Status |
|---|---|
| `error` (message, `id:part` via identifier + format args) | oracle |
| `warning assert` | done |
| `nargin nargout` (frame variables) `varargin` `varargout` | done |
| `feval` `eval evalin('base'|'caller') assignin` | done |
| `mfilename` | done (frame variable) |
| `rethrow lasterr throwAsCaller` | later |

## Linear algebra (M4, `adytum-linalg`)

| Function | Status |
|---|---|
| `inv det rank trace norm cond` | oracle |
| `pinv null orth kron` | oracle |
| `lu qr chol eig svd` (multi-output) | oracle |
| `\` `/` `^` (matrix forms) | oracle |
| `schur rref` | later |

## Environment and IO

| Function | Status |
|---|---|
| `pwd cd filesep fullfile exist which path addpath rmpath` | done (addpath/rmpath are no-ops until the path search lands) |
| `fopen fclose fgetl fgets fread fwrite fprintf(fid,...)` | done (VM file table) |
| `input` | done (reads stdin) |
| `keyboard` `evalc` `dbstack` | later |

## Current builtin table (246 names, extracted from `builtin_names()` on 2026-12-21)

This list is the source of truth for what dispatches in `adytum-builtins`; the
VM additionally provides frame-aware functions (`feval`, `eval`, `evalin`,
`assignin`, `warning`, `assert`, `input`, file IO, `cellfun`/`arrayfun`/
`structfun`, `nargin`/`nargout`/`mfilename`, `isa`, `save`/`load`/`clear`/`whos`,
`methods`/`properties`/`superclass`, `display`, `version`, `getenv`, operator
function names, `str2func`, `rethrow`/`throw`/`lasterr`, `printf`) and
`adytum-linalg` provides the linear-algebra names.

```
Inf, NaN, abs, acos, addpath, all, and, angle, any, asin, atan, atan2, bin2dec, bitand, bitcmp, bitor, bitshift, bitxor, blanks, cat, cd, ceil, cell, cell2mat, cell2struct, char, chol, circshift, class, colon, complex, cond, conj, contains, cos, cosh, cumprod, cumsum, dbstack, deal, deblank, dec2bin, dec2hex, det, diag, diff, disp, double, eig, endsWith, eps, error, evalc, exist, exp, extractBetween, eye, factorial, false, fieldnames, filesep, find, fix, flip, fliplr, flipud, floor, fprintf, fscanf, full, fullfile, func2str, gcd, getfield, hex2dec, horzcat, hypot, i, imag, inf, inputname, int16, int2str, int32, int64, int8, intersect, intmax, intmin, inv, ipermute, iscell, ischar, iscolumn, isdigit, isempty, isequal, isequaln, isfield, isfinite, isinf, isletter, islogical, ismatrix, ismember, isnan, isnumeric, isprime, isreal, isrow, isscalar, isspace, issparse, isstring, isstruct, isvector, j, join, kron, lcm, length, linspace, log, log10, log2, logical, logspace, lower, lu, magic, mat2str, max, mean, median, meshgrid, min, mod, mode, mustBeFinite, mustBeInteger, mustBeMember, mustBeNonnegative, mustBeNumeric, mustBePositive, mustBeReal, mustBeScalarOrEmpty, nan, nargin, nchoosek, ndgrid, ndims, nextpow2, nnz, nonzeros, norm, not, null, num2cell, num2str, numel, ones, or, orderfields, orth, path, permute, pi, pinv, power, primes, prod, pwd, qr, rank, real, realmax, realmin, rem, replace, repmat, reshape, rmfield, rmpath, rot90, round, setdiff, setfield, sign, sin, single, sinh, size, sort, sortrows, sparse, spdiags, speye, split, sprintf, sqrt, squeeze, sscanf, startsWith, std, str2double, str2func, str2num, strcat, strcmp, strcmpi, strfind, string, strings, strjoin, strlength, strncmp, strncmpi, strrep, strsplit, strtrim, struct, struct2cell, strvcat, sum, svd, table, tan, tanh, toeplitz, trace, tril, triu, true, uint16, uint32, uint64, uint8, union, unique, upper, validateattributes, var, vertcat, which, xor, zeros
```

## Date/time and categorical (stdlib, 2026-12-26)

| Function | Status | Case |
|---|---|---|
| `datetime` | parse `yyyy-mm-dd`, `yyyy-mm-dd HH:MM:SS`, `dd-Mon-yyyy`, `now`/`today` (struct with Year/Month/Day/Hour/Minute/Second) | builtins/78-81 |
| `year` `month` `day` `hour` `minute` `second` | component accessors (struct or date string) | builtins/81 |
| `eomday` | last day of month (leap-aware) | builtins/82 |
| `weekday` | 1 = Sunday ... 7 = Saturday | builtins/83 |
| `datenum` | MATLAB-compatible serial date number (days since 0000-01-01) | builtins/84-85 |
| `dateshift` | start/end of year/month/day | builtins/86-87 |
| `duration` | struct with `Seconds` | builtins/89 |
| `between` | duration between two datetimes (seconds) | builtins/88 |
| `categorical` `categories` `countcats` | categorical struct with Categories/Values and counts | builtins/90-92 |

Notes: these are plain structs (fields readable directly), not MATLAB objects;
`datetime` comparisons and arithmetic go through `datenum`/`between`.

## JSON and XLSX (Rust builtins + stdlib, 2026-12-26)

| Function | Status | Case |
|---|---|---|
| `jsonencode` `jsondecode` | serde_json codec: double/logical/char/string/cell/struct/table/sparse <-> JSON; complex/objects unsupported | io/23-24 |
| `writematrix` `readmatrix` | CSV/TSV text plus `.xlsx` (single-sheet SpreadsheetML via `xlsxwrite`/`xlsxread`) | io/18, 21, 25 |
| `writetable` `readtable` | CSV/TSV with header detection, numeric/cell columns | io/19-20, 22, 27-28 |
| `xlsxwrite` `xlsxread` | internal `.xlsx` writer/reader (zip + XML, self-authored) | io/25-26 |

Legacy binary `.xls` is not supported; use `.xlsx` or CSV.
