# stdlib Toolbox Coverage

Self-written MIT `.m` functions in `stdlib/`, loaded by default (see
`default_path_dirs` in `adytum-vm`: `ADYTUM_PATH`, `ADYTUM_STDLIB`, the
installed `$PREFIX/share/adytum/stdlib`, and the in-repo `stdlib/`). Users can
override any function with `addpath` or their own file earlier on the path.

| Function | Status | Track T case |
|---|---|---|
| `fft` | naive DFT (O(n²)), complex-aware | toolbox/10 |
| `ifft` | via `fft`, exact inverse | toolbox/11 |
| `filter` | direct-form IIR | toolbox/12 |
| `conv` | polynomial convolution | toolbox/13 |
| `normpdf` | Gaussian pdf (mu/sigma optional) | unit test only (Octave lacks it) |
| `normcdf` | A&S erf approximation | unit test only (Octave lacks it) |
| `fminsearch` | coordinate descent | toolbox/14 |
| `fzero` | bisection, accepts interval `[a b]` | toolbox/15 |
| `+containers/Map` | handle class with subsref/subsasgn | vm unit test |
| `cov` `corrcoef` | covariance / correlation matrix | toolbox/16-17 |
| `fftshift` | shift vector halves | toolbox/18 |
| `hann` `hamming` | window functions | toolbox/20 (hann unit test only; Octave lacks hann) |
| `fminbnd` | golden-section minimisation | toolbox/21 |
| `fsolve` | secant root finder | unit test only |
| `norminv` | inverse normal CDF (bisection) | unit test only |
| `trapz` `cumtrapz` | trapezoidal integration | toolbox/22-23 |
| `polyval` `polyder` `polyint` | polynomial eval/derivative/integral | toolbox/24 |
| `gradient` | central-difference gradient | toolbox/25 |
| `interp1` | piecewise-linear interpolation | toolbox/26 |
| `find(x, k, 'first'/'last')` | builtin count/direction (toolbox/27) | toolbox/27 |

Notes:
- `mean`, `median`, `std`, `var`, `diff`, `cumprod`, `factorial` are Rust
  builtins (dimension-aware) and were removed from `stdlib/` to avoid
  shadowing the complete implementations.
- `fft`/`ifft` are deliberately naive; a radix-2 iterative version is a
  future optimization.
- License: all files are original MIT code (`Copyright © 2026 Adytum
  contributors`), no third-party `.m` sources.
