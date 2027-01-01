# stdlib Toolbox Coverage

Self-written MIT `.m` functions in `stdlib/`, loaded by default (see
`default_path_dirs` in `adytum-vm`: `ADYTUM_PATH`, `ADYTUM_STDLIB`, the
installed `$PREFIX/share/adytum/stdlib`, and the in-repo `stdlib/`). Users can
override any function with `addpath` or their own file earlier on the path.

The `toolbox` Track T suite has **97 cases** (see `corpus/cases/toolbox/`),
every case recorded from a self-authored golden value.

## Statistics

| Function | Status | Track T case |
|---|---|---|
| `mean` `median` `std` `var` | Rust builtins (dimension-aware) | toolbox/01-04 |
| `cov` `corrcoef` | covariance / correlation matrix | toolbox/16-17 |
| `quantile` | quantiles, linear interpolation, scalar/vector p | toolbox/28-31 |
| `prctile` | percentiles via `quantile` | toolbox/32-33 |
| `iqr` | interquartile range | toolbox/34-35 |
| `zscore` | standardized z-scores | toolbox/36-37 |
| `skewness` | sample skewness (third moment) | toolbox/38-39 |
| `kurtosis` | sample kurtosis (biased fourth standardized moment, not excess; flag=0 unbiased) | toolbox/40-41 |
| `histcounts` | equal-width bin counts | toolbox/42-43 |
| `normpdf` | Gaussian pdf (mu/sigma optional) | toolbox/63-64 |
| `normcdf` | A&S erf approximation | toolbox/65-66 |
| `norminv` | inverse normal CDF (bisection) | toolbox/67-68 |

## Signal processing

| Function | Status | Track T case |
|---|---|---|
| `fft` | naive DFT (O(n²)), complex-aware | toolbox/10, 73-75 |
| `ifft` | via `fft`, exact inverse | toolbox/11, 74 |
| `fft2` | 2-D FFT (columns then rows) | toolbox/50-51 |
| `ifft2` | 2-D inverse FFT | toolbox/52 |
| `fftn` | N-D FFT (delegates to `fft2` for matrices) | toolbox/53 |
| `fftshift` `ifftshift` | half-swap shift and its inverse | toolbox/18, 48-49 |
| `filter` | direct-form IIR | toolbox/12, 78-79 |
| `conv` | polynomial convolution | toolbox/13, 76-77 |
| `hann` `hamming` | window functions | toolbox/20, 71-72 |
| `sinc` | normalized sinc (sin(pi x)/(pi x)) | toolbox/44-45 |
| `square` | square wave | toolbox/46 |
| `sawtooth` | sawtooth wave | toolbox/47 |

## Optimization

| Function | Status | Track T case |
|---|---|---|
| `fminsearch` | coordinate descent, unconstrained | toolbox/14, 80-81 |
| `fminbnd` | golden-section minimisation | toolbox/21 |
| `fzero` | bisection, accepts interval `[a b]` | toolbox/15, 82-83 |
| `fsolve` | secant root finder | toolbox/69-70 |
| `lsqnonneg` | nonnegative least squares (projected coordinate descent) | toolbox/54-55 |
| `fminunc` | gradient descent with backtracking line search | toolbox/56 |
| `ode45` | Dormand-Prince 5(4) adaptive ODE solver | toolbox/90-92, 94 |
| `ode23` | Bogacki-Shampine 3(2) adaptive ODE solver | toolbox/93 |
| `integral` | adaptive composite Simpson quadrature | toolbox/95-99 |

## Polynomials and interpolation

| Function | Status | Track T case |
|---|---|---|
| `polyval` `polyder` `polyint` | polynomial eval / derivative / integral | toolbox/24 |
| `polyfit` `roots` `deconv` | fitting, roots, polynomial division | toolbox/25 |
| `poly` | polynomial from roots (or characteristic polynomial) | toolbox/57-58 |
| `interp1` | piecewise-linear interpolation | toolbox/26, 86-87 |
| `interp2` | bilinear 2-D interpolation | toolbox/59-60 |
| `spline` | natural cubic spline interpolation | toolbox/61-62 |
| `gradient` | central-difference gradient | toolbox/25, 88 |
| `trapz` `cumtrapz` | trapezoidal integration | toolbox/22-23, 84-85 |
| `fft` | see Signal processing | — |

## Builtins used by toolbox cases

| Function | Notes |
|---|---|
| `find(x, k, 'first'/'last')` | count/direction selection | toolbox/27 |
| `diff`, `cumprod`, `factorial` | Rust builtins | toolbox/05, 06, 09 |
| `+containers/Map` | handle class with subsref/subsasgn | vm unit test |

## Notes

- `mean`, `median`, `std`, `var`, `diff`, `cumprod`, `factorial` are Rust
  builtins (dimension-aware) and live in `crates/adytum-builtins`, not
  `stdlib/`.
- `fft`/`ifft` are deliberately naive (see the A-16 item for a radix-2
  iterative rewrite).
- `fftn` handles up to 3 dimensions (sequential 1-D FFTs per dimension);
  N-D indexing (read/write) is supported since the `index_read`/`index_write`
  N-D branches, so `Z(:,:,k)` works.
- `fminunc` and `fminbnd` are local optimisers meant for small problems;
  `fzero`/`fsolve` are root finders.
- License: all files are original MIT code (`Copyright © 2026 Adytum
  contributors`), no third-party `.m` sources.
- Update the golden values with `adytum oracle record --suite toolbox`
  after an intentional change, and keep the numbered cases in
  `corpus/cases/toolbox/` aligned with this table.
