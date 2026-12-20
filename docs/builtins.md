# Builtins Coverage

Status legend: `done` = implemented and covered by tests; `oracle` = also
matched against GNU Octave 11.3.0 via Track T goldens; `later` = scheduled
after M4.

## Constructors and shape

| Function | Status |
|---|---|
| `zeros` `ones` `eye` `linspace` `logspace` `diag` `reshape` `repmat` | done (builtins suite + tests) |
| `magic` | oracle (builtins/08 rank via magic(4); odd/doubly-even/singly-even vs Octave magic(6), magic(10)) |
| `cat` `horzcat` `vertcat` | done |
| `flip` `fliplr` `flipud` `rot90` `circshift` `permute` `ipermute` `squeeze` `tril` `triu` | done (circshift oracle) |
| `meshgrid` `ndgrid` | done (2-output) |
| `rand` `randn` `randi` `rng` | later (M5/M6) |

## Queries

| Function | Status |
|---|---|
| `size` (multi-output) `numel` `length` `ndims` | done |
| `isempty` `isscalar` `isvector` `isrow` `iscolumn` | done |
| `class` `isnumeric` `isreal` `islogical` `ischar` `iscell` `isstruct` `isequal` | done |
| `isnan` `isinf` `isfinite` | done |
| `isa` | later |

## Arithmetic and math

| Function | Status |
|---|---|
| `abs sqrt exp log log2 log10 floor ceil round fix sign` | done |
| `sin cos tan asin acos atan atan2 sinh cosh tanh` | done |
| `mod rem hypot power gcd lcm factorial nchoosek primes isprime` | done |
| `real imag conj angle complex` | done |
| `pi Inf inf NaN nan eps` | done (0-arg scalars) |
| `nextpow2 eps(x) bit*` | later |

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
