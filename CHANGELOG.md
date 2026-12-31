# Changelog

All notable changes to Adytum are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow Semantic Versioning without a `v` prefix.

## [Unreleased]

### Fixed

- RT-01a: general `eig` via balanced complex shifted QR (Givens chasing,
  eps*(|d_j|+|d_j-1|) deflation, `Adytum:NumericalFailure` on budget
  exhaustion); fixed `hessenberg` zeroing that wiped the subdiagonal.
- RT-01b: `eig` eigenvectors via inverse iteration with SVD fallback,
  Rayleigh correction and residual check (`Adytum:NumericalFailure`);
  `eig(A,B)` and `nargout>=3` report `Adytum:Unsupported`.
- RT-01c: `roots` Newton polishing + conjugate pairing; `poly(A)` via the
  new `charpoly` builtin (Hessenberg recurrence) instead of `poly(eig(A))`;
  corrected wrong recorded golden for `poly` round-trip.
- RT-01d: builtin `sqrtm` (Higham-scaled complex Denman-Beavers with
  residual check, eigendecomposition fallback, `Adytum:NumericalFailure`).
- RT-02a: complex-aware reductions `sum`/`prod`/`cumsum`/`cumprod`/`mean`/
  `median`/`var`/`std`/`min`/`max` (Complex storage kept; real path unchanged).
- RT-02b: builtin `fft`/`ifft` (radix-2, mixed-radix 3/5, Bluestein;
  `n`/`dim` arguments, shape-preserving, `ifft` scaled by 1/n).
- RT-02c: builtins `fft2`/`ifft2`/`fftn`/`ifftn` with `m,n`/`sz`
  arguments and per-dimension normalisation.
- RT-02e: complex assignment promotes Double/Single targets to complex
  storage; int targets reject complex; complex display is `a + bi` with 4 decimals.
- RT-02d: unified `'omitnan'`/`'includenan'`/`'all'` options for
  sum/prod/mean/median/var/std/min/max (real and complex); cumsum/cumprod reject flags.
- RT-11a: golden schema v2 with `source {kind, note}`, `oracle record
  --source/--note` + per-case `.meta`, `analytic_required.txt` and per-suite
  `analytic_policy.json` ratchet in `golden_gate.py`; 669 legacy goldens migrated.
- RT-11b: `scripts/independent_probes.sh` with 18 probes, manifest and
  known-fail ratchet (`scripts/probe_manifest.txt`, `scripts/probes_known_fail.txt`),
  plus `make probes`.
- RT-11c: `usability_gate.sh` switches to standard MATLAB table syntax,
  adds standard-syntax checks with `gate_known_fail.txt` ratchet, CI probes job
  and `verify_claims.sh` guard assertions.
- RT-11d: completion definition v2 in docs/testing.md (five criteria,
  `exist>0` no longer counts), 2026-12-30 independent review record in
  docs/acceptance.md with 18 probe verdicts and MB2 self-evaluation voided.
- RT-01e: analytic-truth linalg cases (3x3 similarity eig, eigenvector
  residual, roots cubic/quartic, charpoly, sqrtm) with required-list and
  0.125 linalg analytic-policy ratchet; P01-P03 and P16 probes green.
- RT-02f: `regexp` `'names'` struct output, `eval` return values, cellstr
  `sort`, `pad` sides/padchar, `strcat` cellstr broadcasting, cell transpose.
- RT-08a: top-level `run` uses the whole-script JIT (`compile_script`,
  `ADYTUM_JIT_STATS`), falls back to the VM on refusal/error; function-first
  files with trailing statements lower as scripts with local functions.
- RT-09a: streaming console output (`run_streaming` + `Vm::emit` sink);
  stdout emitted before an error is flushed and preserved; panic hook flushes.
- RT-09b: integer-valued doubles display as plain integers up to 2^53
  (`disp(1234567)`, `disp(999999)`), non-integers keep float/scientific rules;
  `-0.0` prints `0`.
- RT-09c: `warning` prints the full message, `lastwarn` returns/clears
  `[msg,id]`, undefined function/variable errors add `Did you mean ...?` hints.
- RT-09d: built-in help library (`help.rs`) with 4-line entries for 96 core
  builtins (sin/plot/mean/eig etc.); `help <name>` prints them before .m lookup.
- RT-05a: classdef typed property declarations (`count double = 0`) parse
  correctly; literal defaults extended (signs, logicals, `[]`, row vectors).
- RT-05b: superclass class files auto-load from the path (`ensure_class_loaded`),
  missing-parent (`ClassNotFound`) and cycle (`ClassCycle`) errors, default parent
  construction when no explicit constructor exists.
- RT-05c: multi-output method calls `[m,i]=obj.method(...)` lower with the real
  `nout` (fixes value stack underflow); varargout methods honor requested outputs.
- RT-05d: typed `MException` objects in try/catch (identifier/message/stack),
  `MException(...)` builtin, `isprop`, multi-line `getReport`, `throw/rethrow`
  keep identifiers; `stdlib/MException.m` with `getReport` method.
- RT-04d: `containers.Map` API completed (keys/values/isKey/remove/Count
  property/length/isempty), shadowing scripts removed, method dispatch for
  `method(obj, ...)` call syntax, strcmp/strcmpi accept cellstr.
- RT-04a: typed `duration` structs (`Seconds` field): class/isa predicates,
  computed Minutes/Hours/Days, arithmetic/comparison/unary minus in the VM,
  custom display, rewritten `duration.m` (h,m,s / HH:MM:SS / vectors).
- RT-04b: `datetime` arithmetic rewritten: `datetime ± duration`, `datetime −
  datetime` → duration (ms precision), NaT propagation, `isnat`, `NaT` parse and
  display, `days()/hours()/...` accept durations, cross-timezone subtraction errors.
- RT-03a: `TableValue` gains row names/dimension names/descriptions/units/
  user data; `from_columns` with strict row-count, duplicate-name and
  valid-var-name checks (no scalar broadcasting).
- RT-03b: positional `table(...)` constructor with trailing option pairs
  (`VariableNames`/`RowNames`/`DimensionNames`/`VariableDescriptions`/
  `VariableUnits`/`VariableNamingRule`) and `Size`/`VariableTypes` form; name/value
  dialect removed across corpus/examples/stdlib.
- RT-03c: `T.Properties` snapshot read and atomic write-back (renames, row
  names, descriptions/units), `T{rows,cols}` brace indexing, column selection by
  name, subset tables keep properties, unknown-field messages list candidates.
- RT-03d: table `disp` shows header, dashed rule and data rows (RowNames
  column, >20-row truncation); typed struct2table/cell2table/array2table columns;
  table2array rejects mixed types; ismember handles text sets.
- RT-06a: `fzero` rewritten with bracket expansion and Brent's method (IQI/
  secant/bisection, outputs); `fsolve` rewritten with central-difference
  Jacobian, pinv fallback, backtracking line search and outputs; new `optimset`.
- RT-06b: `fminsearch` rewritten with Nelder-Mead simplex (reflection/
  expansion/contraction/shrink, TolX/TolFun/MaxIter/MaxFunEvals, outputs and
  non-convergence warning); `fminunc` delegates with matching outputs.
- RT-06c: `linprog` rewritten as a two-phase dense simplex with Bland's
  rule, full bounds/equalities, exit flags, post-solve constraint validation
  and output struct.
- RT-06e: `anova1`/`anova2` rewritten with analytic p-values via `betainc`,
  ANOVA table cells and stats structs, group/cellstr handling and NoResidual
  errors.
- RT-07a: PNG text pipeline: self-authored 8x8 dot-matrix ASCII font, layout
  margins, title/axis labels (rotated ylabel)/tick labels/legend/sgtitle
  drawing, `format_tick`, `render_png_rgb`; plot SVG goldens re-recorded.
- RT-07b: runtime CJK glyphs: self-written TrueType/TTC parser (glyf, cmap
  4/12, loca, hmtx, composite glyphs) and 4x4 supersampled rasterizer, glyph
  cache, `text_ink` with placeholder box + one-shot `Adytum:NoCJKFont` warning;
  memory caps and `scripts/mem_guard.py`.
- RT-07c: PDF/EPS render non-ASCII text as vector outlines (cubic Beziers,
  placeholder box without a font); `pdf_escape` is ASCII-only; SVG keeps CJK
  text with a CJK font-family fallback list; plot SVG goldens re-recorded.
- RT-07d: `imagesc`/`pcolor` heatmaps with self-authored colormaps
  (`adytum`/`gray`/`hot`/`jet`, `parula` alias), `clim`/`caxis`, `colorbar`
  rendering in PNG/SVG/PDF.
- RT-07e: plot styling: `LineStyle`/`LineWidth`/`Marker`/`MarkerSize`/`Color`,
  format strings (`'r--'`, `'b-o'`), multi-series with Name-Value parsing, styled
  PNG/SVG/PDF line and marker rendering; plot SVG goldens re-recorded.
- RT-07f (1/2): `fplot` adaptive sampling, `text`, `line`, `rectangle`,
  `annotation`, `set`/`get`/`gco`, `zlim`, `tiledlayout`/`nexttile`, `heatmap`
  with PNG/SVG/PDF rendering.
- RT-07f (2/2): `fill`/`patch` polygons (PNG/SVG/PDF), `quiver3`, analytic
  `peaks`, `sphere`/`cylinder` grids, `plotmatrix`, no-op `shading`/`lighting`/`view`.
- RT-07g: pure-stdlib `png_probe.py`, `plot_pixel_checks.sh` pixel/PDF/SVG
  assertions, 6 new plot corpus cases; P12 probe and `gate:png_title` now pass.
- RT-10a: `corpus/api_285.txt` API sample, `scripts/api_gap.py` ledger with
  P/N grading and `--check` matrix consistency gate, `docs/api-gap.md`,
  `xlabel/sgtitle` matrix fix, 1 analytic corpus case (builtins 192).
- RT-10b (1/2): `integral2`/`integral3` (adaptive GK15 + GL10 quad) and
  integer-order `bessely` (series/asymptotic + recurrence); 3 analytic corpus cases.
- RT-10b (2/2): `groupcounts`, `stack`, `unstack`, `pivot`, `mergevars`,
  `splitvars`, `standardizeMissing`, `isundefined`, `ordinal`; 5 analytic cases.
- RT-10c (1/2): `system`/`unix` shell builtins, `textscan`, `xlswrite`;
  3 analytic corpus cases.
- RT-10c (2/2): WAV `audioread`/`audiowrite` (PCM 8/16/24-bit, float32),
  JSON `readstruct`/`writestruct`, `getframe` (cdata from PNG renderer);
  4 analytic corpus cases.
- RT-03e: CSV-quoted `readtable`/`writetable` state machine and 4 analytic
  table cases. RT-04e: timetable/ttsort/retime/synchronize analytic case.
- RT-09f: `--trace-errors` frames and `MException.stack` carry
  `file`, `name`, `line`, `col` via call-site spans.
- RT-09e: generic 4-line help fallback for every registered builtin,
  `adytum doc <name>` / `help -full <name>` manual topic lookup; CLI tests.
- RT-06d: active-set `quadprog` (10 args), SQP `fmincon` (10 args),
  `optimset`/`optimoptions`/`quad`; 5 analytic toolbox2 cases.
- RT-08b: function-level JIT multi-output (per-output cache/compile),
  array-arg numel/length fast path, jit corpus cases + consistency stdout check.
- RT-08d: bench perf cases carry `path` (eval_capture/run); bench_gate
  requires run-path cases; gen_perf_table runs bench and checks PERF_TABLE.
- RT-10d: N-class names completed in compat unsupported table;
  verify_claims asserts every matrix N row is searchable in compat.
- Follow-up: multi-output function-handle calls `[a,b]=f(x)` lower via
  CallOrIndex; `fmincon` nonlcon supports `[c,ceq]` (ceq Jacobian);
  builtins/196 analytic case.
- R3-01: numeric datetime constructor (Y,M,D...), `datestr` formats/
  tokens, `datevec` datenum support; fix two legacy error goldens.
- R3-02: table row/column deletion `T(idx,:)=[]`/`T{idx,:}=[]`; `sortrows`
  supports table + column/direction keys (stdlib/sortrows.m).
- R3-03: complex `sort`/`sort_indices`/`unique`/`unique_outputs` by
  (abs, angle); `sortrows` complex comparison.
- R3-04: char-preserving flip/rot; cellstr/string upper/lower; full
  `sscanf` parsing; `str2num`/`int2str`/`num2str` formatting fixes.
- R3-05: cell2mat block validation (DimensionsMismatch, no panic),
  CLI catch_unwind -> Adytum:InternalError, scripts/panic_scan.sh (210 snippets).
- R3-08: generalized `eig(A,B)` via B\A and N-D `permute`/`ipermute`.
- R3-10: CLI help wording (self-developed), path-independent `doc`
  (exe/share/manual search), remove MATLAB-compatible wording + verify assertion.
- R3-09: warning on/off/query state machine; lastwarn records suppressed warnings.
- R3-12: isinteger/isfloat/isbetween/months/celldisp/axes/quadl/writecell,
  typecast, CSV readcell, calendarDuration+duration; onCleanup/timer N.
- R3-06 (part): inverse trig/hyperbolic, erfcx/erfinv, lsqminnorm,
  funm, svds, interp3; qz/gsvd declared unsupported.
- R3-06 (part): hess/schur (orthogonal Hessenberg/Schur) and griddata nearest.
- R3-07: legend sample uses line color; imagesc integer ticks; image/meshz/
  polar/fill3 stdlib wrappers; R3-06 P-class closure.
- R3-11: statement-level JIT for mixed `eval` scripts (loops JIT, calls VM);
  eval 1e6 loop ~0.005s; jit_consistency eval checks.
- R3-13/R3-14: R3 acceptance summary + U/M re-evaluation; fresh blind test
  scripts/r3_14_blind_test.py (200 expr + 30 scripts, 0 wrong/0 panic);
  install/offline bundle verification (no tag/Release per policy).
- MATLAB gap closure: readlines/writelines/regress/sound/fimplicit and
  pcg/gmres/bicg/minres solvers (P gaps 13 -> 4).
- MATLAB alignment batch: cart2pol/pol2cart/cart2sph/sph2cart, wrapToPi/
  wrapTo2Pi/unwrap, betaln, savefig/hgsave, xline/yline.
- Special functions: psi, ellipke, besseli, besselk with known-value cases.
- Builtin swapbytes; stdlib fplot3, compass, quad2d.
- Matrix/stats batch: isbanded/issymmetric/ishermitian/vecnorm/peak2peak/standardize.
- Image batch: imdilate/imerode/imopen/imclose/imfill/imgaussfilt/imbinarize/im2bw.
- Window batch: hanning/blackman/rectwin/kaiser/bartlett/triang/bohman/
  gausswin/tukeywin/window.
- Control basics: tf/ss/zpk descriptors, tf2zp/zp2tf, tf2ss/ss2tf.
- Control frequency: freqresp/pole/zero/feedback.
- Control time/plot: step, impulse, bode.
- Control state: ctrb/obsv/minreal/acker/place/lsim.
- Probability/inverse: erf/erfc accuracy upgrade (incomplete gamma);
  erfcinv/gammaincinv/betaincinv/expint/poissrnd/binornd/betarnd.
- Distributions: lognpdf/logncdf/logninv, wblpdf/wblcdf/wblinv, raylpdf/raylcdf/raylinv.
- Graph basics: graph/digraph/adjacency/degree/neighbors/distances/shortestpath/conncomp.
- Stats/ML basics: pdist, squareform, unifrnd, chi2rnd, trnd, frnd.
- ML basics 2: pdist2, confusionmat, knnclassify.
- Image core: mat2gray, im2double/im2uint8/im2uint16, rgb2hsv/hsv2rgb, ind2rgb, imhist.
- Binary image: bwconncomp, bwmorph, bwareafilt.
- Table utilities: movevars, convertvars.
- Numeric/signal: polyvalm, fftconv, findpeaks, wiener2.
- Transforms: dct/idct, fwht, xcov.
- Reciprocal/degree trig: cscd/secd/cotd, coth/sech/csch, acot.
- Linalg more: linsolve, sylvester, lyap, rcond, condest.
- Orthogonal polynomials: chebyshevT/U, hermite, laguerre, jacobiP.
- Special functions: sinint, cosint, fresnel, besselh.
- File IO utilities: csvread/csvwrite/dlmwrite/importdata/today.
- Geometry: affine2d, fitgeotrans.
- Clustering: kmedoids, silhouette.
- Stat tests: ztest, ranksum, kruskalwallis.
- string constructor: cell and integer array conversion.
- char constructor: cell -> char matrix with space padding.
- Char classes / filesystem: isalpha/isalnum/ispunct/isupper/islower/isdir.
- RT-12a/12c (baseline): compat support-level table + 18-row difference
  ledger; `doc_claims_check.sh` wired into Makefile ci and CI.
- RT-12b/12c: `gen_perf_table.py` generated PERF_TABLE baseline in
  usability.md, manual/quickstart `table('A')` dialect removed, doc_claims_check
  extended (perf table + dialect) and closed out.
- RT-08c1: honest `parfor` documentation — `help parfor` says sequential
  (ADR 0017), compat heading renamed to single-threaded, verify_claims rejects
  unqualified parallel-execution claims.

### Added

- N-dimensional indexing: reads and writes with three or more subscripts
  (`Z(:,:,k)`, `Z(1,2,2) = v`), column-major strides.
- `format long` / `format short` display switch; `disp` follows the current
  format. `who`, `close`, `more`, `echo`, `diary`, `pause`, `beep`, `clc`.
- `adytum pkg install|list|remove|info` package manager (`+ns` packages),
  example packages under `packages/`, `docs/packages.md`.
- `adytum lsp` (JSON-RPC over stdio: diagnostics, completion) and a VS Code
  client template in `editors/vscode/`.
- `loadlibrary` / `calllib` / `libisloaded` / `unloadlibrary` via the new
  `adytum-ffi` crate (host builds); `--trace-errors` CLI flag.
- `oracle run --suite syntax` (25 clean + 7 error files) and `--suite
  syntax-errors`; `oracle run --suite plot`/`formats` help hint fixed.
- Graphics: PDF export (`saveas('x.pdf')`), `drawnow`, plot aliases
  (contour3/quiver/scatter3/slice/surf3/histogram/histogram2/boxplot/surfc/
  meshc/waterfall/ribbon/trisurf/bar3/hist3/stem3/compass/feather/polarplot/
  pie/pie3).
- Stdlib additions: categorical (==, ~=, iscategorical, addcats, renamecats,
  removecats, reordercats, mergecats), datetime numeric serial + addtodate +
  datevec + Format/datestr, duration constructors, filesystem helpers
  (fileread/filewrite/fileparts/dir/mkdir/rmdir/delete/copyfile/movefile/
  pathsep/tempdir, isfile/isfolder/isabsolute), numerics (cummax/cummin/
  movmean/movsum/histc, bounds/rescale/isdiag/istriu/istril/discretize,
  normalize/accumarray, iscellstr, deg2rad/rad2deg/degree trig/sec/csc/cot,
  dot/cross/rref, gamma/beta/erf/erfc, nthroot/idivide, rms/range/normrnd/
  smooth/medfilt1, entropy/randsample/datasample, filter2/fspecial/imfilter/
  medfilt2, vander/hilb/pascal/hankel/compan/detrend, conv2, pagemtimes,
  ifftn, 3-D fftn, table2array/array2table).
- `bench --suite scale` (6 larger workloads with `rss_mb`), `--suite syntax`
  oracle coverage; JIT scalar ops extended (`~`, `&`/`|`, unary `+`, math
  builtins `abs sqrt floor ceil min max sin cos ... round fix sign mod rem
  length numel isnan isinf isfinite`, `jit.math_builtins` smoke case).

- Further stdlib: `insertBefore`/`insertAfter`/`eraseBetween`/`substr`/
  `splitlines`/`isstrprop`, `setxor`/`ismembertol`/`uniquetol`,
  `movmedian`/`movmax`/`movmin`/`movprod`/`movvar`/`movstd`,
  `nanmean`/`nanmedian`/`nanstd`/`nanvar`/`nanmax`/`nanmin`/`nansum`,
  `pow2`/`signbit`/`flintmax`, `repelem`/`flipdim`/`padarray`,
  `isdeployed`/`ismcc`, `mkpp`/`ppval`/`pchip`, `expm1`/`log1p`,
  `bitget`/`bitset`, `base2dec`/`dec2base`, `mad`/`geomean`/`harmmean`/
  `trimmean`, `histcounts2`, `rat`/`rats`, `nargchk`/`genvarname`,
  `datevec`/`addtodate`, `interp1` `'spline'`/`'pchip'` methods.
- VM perf: in-place `c{k}=v` (cell_struct ~100 -> ~22 ms), `load_dims` and
  `pop_slots` fast paths (vec_index_inc ~112 -> ~75 ms).

- Statistics distributions & tests: `gammaln`/`betacf`/`betainc`/`tcdf`/`ttest`/
  `ttest2`/`fcdf`/`anova1`/`tinv`/`finv`/`fpdf`/`tpdf`/`chi2cdf`/`chi2pdf`/
  `chi2inv`/`gammainc`/`expcdf`/`exppdf`/`expinv`/`poisspdf`/`poisscdf`/`poissinv`/
  `geopdf`/`geocdf`/`geoinv`/`unifpdf`/`unifcdf`/`unifinv`/`binopdf`/`binocdf`/
  `binoinv`; plus `table2struct`/`struct2table`/`table2cell`/`cell2table`,
  `fillmissing`, `isoutlier`/`rmoutliers`, `pchip`/`mkpp`/`ppval`.

### Fixed

- Complex indexed assignment via 2-D/N-D subscripts keeps the imaginary part.
- `reshape(A, n)` single size argument computes `n x (numel/n)`.
- `index_write` N-D branch uses source dimension strides for linear offsets.
- `docs/README` link to ADR 0011 points to the actual file.

### Tooling / Docs

- `scripts/jit_consistency.sh`, `scripts/coverage.sh` (`COVERAGE_CRATE`),
  `scripts/gen_coverage_matrix.py`, `scripts/compat_scan.py`,
  `scripts/gen_builtins_doc.py`, `scripts/sign`/`verify_sums.sh`,
  `scripts/test_counts.py`; SBOM attached to release 1.0.0.
- New docs: embedding.md, packages.md, formats-matrix.md, coverage-matrix.md,
  faq.md, manual chapters, and regenerated api-reference/builtins tables.

## [1.0.0] - 2026-12-28

### Added (completion cycles)

- `adytum-jit`: `for` loops over scalar ranges (`a:b`, `a:step:b` via
  `Bin(Colon)`/`Colon3` feeding `LoopInit`/`LoopNext`) compile to a Cranelift
  counter with an empty-range guard and back-edge; `perf.for_loop_1e7` ~4.8 ms.
  Bench smoke gains `jit.for_range` (8/8 cases, `jit_cases_passed = 2`).
- new crate `adytum-formats` (MIT, pure Rust, self-authored): `inspect()` for
  `.slx` (ZIP + `simulink/blockdiagram.xml` blocks/lines), `.mlx`
  (`matlab/document.xml` + images), `.fig` (MAT v5 `hgS_070000` children),
  `.p` (identify), `.mlapp`/`.app`/`.sldd` (identify), `.mat`/`mat73`;
  `Adytum:FormatError` for unknown/corrupt input.
- CLI: `adytum formats inspect|extract|render <file>` (`render` redraws `.fig`
  line children through the graphics stack); `oracle run --suite formats`
  with 6 self-authored samples/goldens.
- graphics stack: per-figure multiple axes with `subplot(m,n,k)`, `scatter`,
  `bar`, `hist`, `legend`, `axis`/`xlim`/`ylim`, 3D `plot3`/`surf`/`mesh`
  (axonometric projection), `gca` handle struct, `sgtitle`.
- table: `groupsummary` (sum/mean/max/min/median/std/count), `innerjoin`,
  `outerjoin`, `rowfun`.
- datetime: comparison/subtraction operators, `TimeZone` field with
  `datetime(s,'TimeZone',tz)`, cellstr arrays, `sort` (asc/desc),
  `tzoffset` fixed-offset durations.
- builtins: `strtok`, `strjust`, `isvarname`, `issorted`, `blkdiag`, `perms`,
  `randperm`, GPU CPU-fallback surface (`gpuArray`/`gather`/`isgpuarray`/
  `gpuDeviceCount`), `help` reads `.m` signatures/doc comments.
- diagnostics: runtime and syntax errors carry `file:line:col`
  (`AdytumError::RuntimeAt`, per-function statement spans, optimizer remap).
- usability/perf: `bench/usability_baseline.json` + U5 gate in
  `scripts/usability_gate.sh` (5 categories, 2.0x, red-probe verified),
  `bench_gate.py` absolute ceilings, `perf.fft_1024` / `perf.csv_read_10mb` /
  `perf.str_concat_1e5` cases, RSS peaks recorded.
- docs: `docs/platforms.md` CI evidence, `docs/testing.md` per-crate test
  counts, `docs/reverse-formats.md` implementation status; Track T corpus
  grows to 464 goldens across 10 suites (adds `formats`).
- sparse: indexed assignment `S(i,j)=v` (CSC rebuild, zero deletion, growth).

### Added (M6+ follow-ups)

- `adytum-mat73`: MAT v7.3 (HDF5) read/write in pure Rust via `hdf5-pure`
  (MATLAB userblock + `MATLAB_class` conventions, serde JSON bridge):
  numeric/complex matrices, char, struct, cell and table columns; `load`
  auto-detects v7.3, `save(..., '-v7.3')` writes it. ADR 0012 accepted.
- handle-class reference semantics (`Arc<Mutex>` fields, value classes keep
  copy-on-write), superclass inheritance for properties/methods, and
  `subsref`/`subsasgn` overloading for `()`/`{}` indexing.
- `arguments` size validators (`x (1,1) double`) enforced at runtime.

- `table` type (`Value::Table`): `table('name', value, ...)` constructor,
  dot access to columns, table display; `TableValue` API in `adytum-core`.
- `classdef` inheritance: `classdef Child < Parent`, inherited properties and
  methods (method lookup walks the superclass chain).
- `arguments` name-value parameters: `opts.Scale double = 3` declarations,
  runtime struct binding from `f(x, 'Scale', 2)` calls, defaults applied.
- `adytum-mlx`: minimal `.mlx` (OPC zip) round trip: writes a live-script
  document with embedded `.m` code and extracts code paragraphs back.
- `adytum-wasm`: browser REPL bindings (`WasmRepl.eval/workspace_size` via
  wasm-bindgen) with `examples/wasm/index.html`.
- `stdlib/`: 15 self-written MIT `.m` toolbox functions (`mean`, `median`,
  `std`, `var`, `diff`, `cumprod`, `normpdf`, `normcdf`, `factorial`, `fft`,
  `ifft`, `filter`, `conv`, `fminsearch`, `fzero`) loaded via `addpath`.

### Added (final completion round)

- Numeric constants: `realmax`, `realmin`, `intmax`, `intmin`; introspection:
  `dbstack`, `inputname`, `evalc`.
- Nested functions with shared parent workspace (copy-in/copy-out of locals,
  `FunctionCode.nested` flag; `nested_functions_share_parent_workspace` test).
- `classdef` value-class basics: structured parser for `properties` with
  defaults and `methods`, `Value::ClassObject` with field get/set, class registry
  in the VM, constructor invocation, bound-method handles for `obj.method()`,
  `classdef_value_class_basics` test verifying `Point(3, 4)` properties and
  `p.norm() == 5`.
- `sscanf` / `fscanf` using a shared MATLAB-style format parser (`%d %f %g %s
  %c %%`, widths, literal separators); multi-output assignment verified.
- Compressed `.mat` writing (`write_bytes_compressed` /
  `write_mat_compressed`, `miCOMPRESSED` with flate2 zlib), roundtrip test.

### Added

- M3 builtins bulk: sets/sorting (`sort sortrows unique ismember setdiff union
  intersect any all nnz`), number theory (`factorial nchoosek primes isprime
  gcd lcm`), extra math/trig, shape ops (`cat horzcat vertcat flip fliplr
  flipud rot90 circshift permute squeeze tril triu logspace meshgrid ndgrid`),
  strings (`strcmp* strcat strrep strfind strsplit strjoin strtrim blanks
  deblank upper lower isspace isletter isdigit str2double str2num mat2str
  dec2bin bin2dec dec2hex hex2dec`), cells/structs (`cell num2cell cell2mat
  struct fieldnames isfield getfield setfield rmfield orderfields cell2struct
  struct2cell`), `magic` (Siamese / doubly-even / Kraitchik singly-even),
  environment helpers (`exist pwd cd filesep fullfile which path addpath
  rmpath`), `inf`/`nan` aliases.
- VM: `varargin`/`varargout`, frame variables `nargin`/`nargout`/`mfilename`,
  `feval`, `eval`/`evalin`/`assignin`, `warning`/`assert`/`input`, file table
  with `fopen/fclose/fgetl/fgets/fread/fwrite/fprintf(fid,...)`, uniform
  `cellfun`/`arrayfun`/`structfun` output with `'UniformOutput', false`,
  `\`/`/`/`^` routing to linalg, typed concatenation (char/Int/Single/logical).
- M4 `adytum-linalg`: LU (partial pivot), Householder QR + least squares,
  Cholesky, one-sided Jacobi SVD, Hermitian Jacobi eig, Hessenberg + shifted
  QR general eig with inverse iteration vectors, `inv det rank trace norm
  cond pinv null orth kron` and `matrix_power`; complex throughout.
- Track T harness: `scripts/oracle_dump.m`, `scripts/oracle_case.m`,
  `scripts/generate_golden.py`, `corpus/self_cases/*` + `corpus/golden/*` (193 cases),
  `adytum-bench::oracle` runner and `adytum oracle run --suite <name> [--json]`
  (exit 0 only when every case matches, `adytum.oracle/v1` report).
- `scripts/parse_rate.py` (its dialect-guard option) and sampling notes
  in `docs/compat.md`.
- `docs/builtins.md` coverage table v1; Track T compatibility tables with
  verified rows in `docs/compat.md`.
- M5 `adytum-jit` (Cranelift 0.138): JIT fast path for straight-line scalar
  double bodies, VM/JIT equality checked in bench smoke (`jit.scalar_chain`),
  ADR 0007 documents the single allowed `unsafe` boundary.
- `adytum bench --suite perf --json`: six benchmarks (scalar loop 1e7,
  `A(i)=A(i)+1`, Fibonacci recursion, 1000×1000 matmul, `sum`, string
  concat); recorded in `bench/README.md`.
- Fixed empty-array concatenation filter (`[s 'ab']` with `s=''`).
- M5: `adytum-ir::opt` constant-folding peephole pass (to fixpoint, branch
  remap) wired into `lower()`; `adytum-jit` parameterised functions
  (`run_with`), function-level call-count trigger in the VM
  (`jit.function_trigger` covered by unit test), `Session::jit_compiled_count`.
- rand/rng: MT19937 (`Vm::rng`, ADR 0008), `rand/randn/randi/rng`,
  `rng('default'|'shuffle'|seed)`, `randn` Box-Muller cache.
- Path and package resolution in the VM: `addpath/rmpath/path/genpath/which/
  exist` (real), external `.m` loading + cache, dotted `pkg.fn` calls,
  `import pkg.*`/`pkg.fn`, nested `+a/+b/fn.m`, `private/`; ADR 0009.
- VM builtins: `narginchk/nargoutchk/rethrow/throw/throwAsCaller/lasterr/
  printf/isa`; error-path Track T cases core 81–84.
- Fuzz: `crates/adytum-vm/examples/vm_fuzz.rs` (parse→lower→VM).
- Function handles: anonymous handles keep their source text; `func2str`
  (named → `@name`, anonymous → source text) and `str2func('@(x) ...')`
  (VM compiles the expression in the caller frame).
- cs-list: struct-field expansion `Insn::FieldReadAll` in call arguments,
  matrix/cell literals and multi-output assignment RHS; multi-assignment now
  uses stack marks (`StackMark`/`PickBottom`/`StackUnwind`) so a cs-list
  with more values than targets assigns positionally
  (`[a,b] = s.a`); `varargout{:}` forwarding verified. Track T core/87.
- cs-list expansion: `c{:}` / `C{:,j}` emit `CellExpand` so `f(c{:})`,
  `[c{:}]`, `{c{:}, x}` expand elements across call arguments and matrix/cell
  construction; anonymous-function captures are snapshotted by the VM from
  the frame (free names resolving to functions such as `sin` no longer break
  `@(x) sin(x)`); concat of an unexpanded cell is a clean error instead of a
  panic. Track T cases core/85, core/86.
- M6 start: `adytum-mat` MAT Level 5 (v5/v6 uncompressed) reader/writer
  (double/complex/single/int*/uint*/logical/char/cell/struct, small+standard
  tags, UTF-8/16/32 char payloads on read); VM `save`/`load`/`clear`/`whos`;
  CLI `adytum mat ls`; round-trip verified with the self-developed MAT
  writer and reader. Reading zlib `miCOMPRESSED` elements (`-mat7-binary` /
  `-v7`) is supported (flate2 rust_backend); `-v7.3` HDF5 remains open.
- C ABI (`adytum-capi` → `libadytum` cdylib + `include/adytum.h`): opaque
  session handle, eval with console output/error strings, workspace length,
  version, string free; C smoke program `examples/capi/smoke.c`, Makefile
  `capi-smoke` target and CI job; ADR 0010.
- WASM target: JIT dependency cfg-gated off wasm (VM-only backend), CI check
  `cargo check --workspace --exclude adytum-jit --target wasm32-unknown-unknown`
  passes, release `adytum.wasm` size report in `docs/wasm.md` (23,125 bytes).
- Copy-on-write array buffers: all `adytum-core` array types store their
  data in `Arc<Vec<T>>`; cloning a `Value` shares storage and mutation goes
  through `Arc::make_mut` (value semantics preserved, cheaper copies).
- Nested function definitions compile into the unit function table (callable
  by name; parent-workspace sharing not yet implemented, documented in
  `docs/compat.md`).
- CI: `fuzz-nightly.yml` runs the lexer/parser and lowering/VM in-process
  fuzzers for one hour each nightly (`workflow_dispatch` supported).
- `arguments` blocks: structured parse (`ArgEntry`: name, class, default),
  bytecode prologue with `ParamMissing` guards and `CheckClass` runtime
  validation, `FunctionCode::min_args` for required-argument counts;
  name-value struct entries and size validators are recognised but not
  enforced yet (documented in `docs/compat.md`).

- Workspace skeleton with eight crates (`adytum-core`, `adytum-syntax`,
  `adytum-ir`, `adytum-vm`, `adytum-builtins`, `adytum-linalg`,
  `adytum-bench`, `adytum-cli`).
- `adytum` CLI contract: `--version`, `--help`, subcommand stubs with
  milestone messages, exit codes 0/1/2/3.
- `adytum bench --suite smoke --json` emitting one-line `adytum.bench/v1`.
- Corpus manifest and oracle metadata tooling.
- Project documentation, CI workflow, `deny.toml` license allowlist and
  release Makefile.
- `adytum-syntax`: hand-written lexer (numbers incl. hex/imaginary, strings,
  transpose disambiguation, `...` continuations, `%` / `%{ %}` comments,
  whitespace-aware tokens) and recursive-descent parser (assignments,
  control flow, functions, anonymous handles, matrix/cell literals,
  command syntax, `arguments` / `classdef` opaque blocks) with `A1xx`/`A2xx`
  diagnostics and statement-boundary recovery.
- `adytum parse <file.m> [--json]` / `adytum check <file.m>` emitting the
  `adytum.parse/v1` report.
- Syntax corpus: 25 valid and 7 error cases under `corpus/syntax*`,
  registered with SHA-256 hashes in `corpus/manifest.json`.
- `adytum-core` value model expansion: `Complex` + complex arrays,
  `SingleArray`, integer arrays with all eight `IntKind` saturating kinds,
  `LogicalArray`, `CharArray` (UTF-16), `CellArray`, `StructArray` with ordered
  fields, `FunctionHandle` (named + anonymous captures), `MException`,
  `promote_binary` MATLAB promotion rules, and the `Colon` index marker.
- `adytum-ir`: stack-machine bytecode, AST lowering with variable-first scope
  analysis, constant pool in instructions, function table for local/anonymous
  functions, loop fixups for `break`/`continue`, `try/catch` regions,
  short-circuit conditions, multi-output calls, chained lvalue write-back via
  temp slots, `shift_anonymous` for session merging.
- `adytum-vm`: bytecode interpreter with frames, global/persistent
  workspaces, recursion limit 500, runtime variable-first fallback,
  `try/catch` via MException struct, indexing read/write (linear, 2-D, `end`,
  colon, logical masks, growth, deletion), implicit expansion and matrix
  multiply, matrix/cell construction with concatenation, anonymous handles,
  display with `ans` capture. `Session` provides a persistent REPL workspace.
- `adytum-builtins`: first builtin table slice (constructors, queries,
  elementwise math, reductions, string formatting, casts, error) and display
  formatting (`format short`/`format long`, `disp`). Coverage in
  `docs/builtins.md`.
- CLI: `adytum eval "<code>"`, `adytum run <file.m>`, `adytum repl` are live;
  `oracle` remains the only registered stub. New contract tests for eval, run
  and repl.
- Bench smoke: `vm.eval_stub_m2` replaced by `vm.eval_sum` executing
  `x = 0; for k = 1:10; x = x + k; end; x` → 55.

### Initial 1.0.0 snapshot (2026-12-23)

Stable release: the rc.1 surface plus default parameter values,
`table` self-golden suite, golden gate, compressed-v7 default `save`,
Dependent/Constant/protected access modifiers, stdlib expansion and the
public-corpus parse/execution sampling fixes.

### First release candidate (1.0.0-rc.1)

- Full Track T: 8 suites (core/builtins/linalg/program/sparse/lang/toolbox/io),
  310 self-developed golden cases across 8 suites.
- Syntax: arguments (positional, name-value, Repeating, validators, dynamic
  sizes), classdef (value/handle, inheritance, access modifiers, events,
  subsref/subsasgn, overloads), nested functions with shared workspaces,
  Default parameter values.
- Data: `.mat` v5/v6/v7/v7.3 (big-endian read, sparse, string/table roundtrip),
  `.mlx` read/write/run, C ABI (shared + static, wasm-bindgen REPL).
- JIT: straight-line scalar + branches/while loops, 120 generated consistency
  programs; IR constant folding and dead-code elimination.
- Verification: `make ci` (fmt/clippy/deny/test/bench/capi/wasm/oracle),
  headless Chromium WASM smoke, MAT/MLX fuzz targets, self-developed corpus
  sampling.

### What Adytum is

Adytum (洞渊) is a MATLAB-compatible `.m` runtime in Rust: a hand-written
lexer/parser, a bytecode VM, column-major values with MATLAB class rules,
a builtin library, pure-Rust dense linear algebra, an optional Cranelift JIT,
Track T self-developed golden corpus, `.mat` v5/v6/v7.3 and `.mlx`
I/O, a C ABI and WASM bindings. MIT-licensed with a permissive-only
dependency allowlist.

### Pre-release highlights (1.0.0-alpha.1 -> 1.0.0-rc.1)

- M1-M5 complete: syntax, value model/VM, builtins, linear algebra, JIT.
- Track T: 8 suites, 300+ cases matched against self-authored golden values
  (early releases used an external reference, removed and re-recorded on
  2026-12-23).
- M6+: string/table/classdef (value+handle, inheritance, subsref),
  arguments validators + name-value, nested functions with shared
  workspaces, sparse matrices, `.mat` v7.3 (HDF5, pure Rust), `.mlx`,
  C ABI (`libadytum`), WASM REPL bindings, stdlib toolbox.
- Initial M0 skeleton (2026-12-19): core `Dims`, column-major
  `NumericArray`, shared `AdytumError`; CLI and benchmark harness stubs.

### Corpus origin

All Track T cases, golden values, generators and documentation are
self-developed under MIT (`corpus/sources.json`, `corpus/oracle.json`,
`docs/corpus-sampling.md`). The self-developed engine records its own goldens
via `adytum oracle record`; no external oracle runtime or third-party corpus
is used, linked or distributed.
