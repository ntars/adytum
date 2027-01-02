# MATLAB Compatibility Decisions (自研语料)

Every row records an observed or decided behaviour. Rows without a date are
open questions; rows marked **match** have a Track T case; rows marked
**diff** were tested and Adytum deliberately differs (reason required).

Status tags: `match` — agrees with the self-developed golden corpus; `diff` — deliberate difference;
`unsupported` — intentionally out of scope; `open` — not yet tested.


## Support level (1.x)

| Level | Count | Note |
|---|---|---|
| Fully aligned | 1383 | implemented names with Track T golden coverage |
| Partial | 0 | no open P-class gaps (see api-gap.md) |
| Not supported (N) | 25 | out of scope; declared below (compat#unsupported) |

## 18-row difference ledger (RT-12a)

| # | Difference / defect | Reproduction (command or value) | Impact | Status | Related card |
|---|---|---|---|---|---|
| 1 | eig general matrix | `eig(rand(5))` residual | W1 | 已修(RT-01b) | RT-01b |
| 2 | roots polynomial | `roots([1 0 -1])` -> [1;-1] | W1 | 已修(RT-01c) | RT-01c |
| 3 | sqrtm general | `sqrtm(A)*sqrtm(A)` residual | W1 | 已修(RT-01d) | RT-01d |
| 4 | complex reduction | `sum/prod` complex | W1 | 已修(RT-02a) | RT-02a |
| 5 | fft shape/roundtrip | `fft/fft2/fftn` shapes | W1 | 已修(RT-02b) | RT-02b |
| 6 | run path performance gap | `adytum run loop1e7` | W1 | 已修(RT-08a) | RT-08a |
| 7 | handle default properties / inheritance / multi-output methods | classdef | W2 | 已修(RT-05b) | RT-05 |
| 8 | date dtype / arithmetic | `datetime+days` | W2 | 已修(RT-04b) | RT-04 |
| 9 | table construction / Properties / disp / struct2table | `table(...)` | W2 | 已修(RT-03a) | RT-03 |
| 10 | Map / regexp names / eval / omitnan / sort cellstr / pad / strcat / cell transpose | `containers.Map` | W2 | 已修(RT-10a) | RT-10a |
| 11 | optimization / root-finding / stats signatures | `fzero/fsolve/fminsearch/linprog/anova1` | W2 | 已修(RT-06) | RT-06 |
| 12 | plot text / CJK / imagesc / style | `title('正弦')`, `imagesc`, `r--` | W2 | 已修(RT-07) | RT-07 |
| 13 | error stdout lost / disp integers / help | `disp(int32)` | W1 | 已修(RT-09) | RT-09 |
| 14 | missing functions | `exist('optimset')` | W3 | 已修(RT-10a) | RT-10a |
| 15 | golden blind spots | `corpus/analytic_required.txt` | W0 | 已修(RT-11) | RT-11 |
| 16 | gate dialect | `usability_gate.sh` table('A',...) | W0 | 已修(RT-11c) | RT-11c |
| 17 | headless / parfor | `figure; plot` headless | W0 | 已修(RT-11b) | RT-11b |
| 18 | non-target toolboxes (GUI/Simulink/web/xml/symbolic) | `exist('uifigure')` | W3 | 不支持(非目标) | RT-10d |

## Naming and identifiers

| Topic | MATLAB | Adytum | Status | Date |
|---|---|---|---|---|
| Case sensitivity | Case-sensitive identifiers | Same | match | 2026-12-19 |
| Identifier characters | Letters, digits, `_`; cannot start with a digit | Same planned | open | — |

## Literals

| Topic | MATLAB | Adytum | Status | Date |
|---|---|---|---|---|
| Underscores in numeric literals | MATLAB rejects (`1_000` is an error) | Not accepted; `1_000` lexes as number `1` followed by identifier `_000` and fails with A103 (invalid numeric literal) | diff (lexer-enforced) | 2026-12-19 |
| Double-quoted strings | MATLAB R2017a+ `string` | Lexer accepts `"..."` with `""` escapes and the parser builds a char literal (M6 前按 char 处理) | diff (decided) | 2026-12-19 |
| `#` line comments | MATLAB rejects | Not accepted: lexer emits diagnostic A101 and an error token | diff (decided) | 2026-12-19 |
| `%{ ... %}` block comments | Must occupy their own lines | Only recognised when alone on the line; otherwise the `%` starts a line comment. Unterminated block reports A104 | match (implemented M1) | 2026-12-19 |
| `1i` / `2.5j` imaginary literals | Accepted | Accepted in lexer (`0x1F` hexadecimal too) | match (lexer, M1) | 2026-12-19 |

## Operators and matrix whitespace

| Topic | MATLAB | Adytum | Status | Date |
|---|---|---|---|---|
| `-2^2` | `-4` (`^` binds tighter than unary minus) | Same: parser gives `^` higher binding power than unary minus | match (parser, M1) | 2026-12-19 |
| `[1 -2]` vs `[1 - 2]` | Matrix-literal whitespace is significant: first is two elements, second one | Same: parser breaks the element on a spaced `+`/`-` followed tightly by its operand (token `space_before` flags) | match (parser, M1) | 2026-12-19 |
| `[a' b]` vs `[a ' b']` | Space before `'` changes meaning (transpose vs char start) | Same: adjacency to a value-ending token selects transpose, otherwise the `'` starts a char literal | match (lexer, M1) | 2026-12-19 |

## Numeric semantics

| Topic | MATLAB | Adytum | Status | Date |
|---|---|---|---|---|
| `1/0`, `-1/0`, `0/0` | `Inf`, `-Inf`, `NaN` | Inf / -Inf / NaN | match (planned M2) | — |
| `NaN ~= NaN` | true | Same | match (planned M2) | — |
| `round` tie-breaking | Half away from zero | Same (`f64::round`): `round(2.5)=3`, `round(-2.5)=-3` | match (implemented M2, oracle pending) | 2026-12-19 |
| `mod` vs `rem` sign | `mod(-1,3)=2`, `rem(-1,3)=-1` | Same (`mod` follows divisor, `rem` follows dividend) | match (implemented M2, oracle pending) | 2026-12-19 |
| Integer arithmetic overflow | Saturates at type limits | Same | open | — |
| `0:0.1:1` element count | 11 elements, end exactly 1 | Count `floor((stop-start)/step + 1e-10)+1`, last element snapped to stop | implemented (oracle pending) | 2026-12-19 |
| `'` vs `.'` | Conjugate transpose vs transpose | Same (complex values conjugated on `'`) | implemented M2 | 2026-12-19 |
| `end` inside index | Binds to the indexed array/dimension | Linear index: `numel`; 2-D: size of that argument position | implemented M2 (nested call targets documented as limitation) | 2026-12-19 |

## Error identifiers

| Topic | MATLAB | Adytum | Status | Date |
|---|---|---|---|---|
| Error `identifier` namespace | `MATLAB:...` | `Adytum:...` (self-developed namespace) | match (implemented) | 2026-12-19 |

## Unsupported by design

| Feature | Reason | Status |
|---|---|---|
| `.slx` Simulink evaluation | `adytum formats inspect` parses the OPC/XML model graph (blocks/lines); Simulink semantics are not implemented (separate K1 project) | file-level inspection |
| `.fig` / `.p` | `.fig` is inspected as a MAT v5 container (`hgS_070000` figure object, children summary) and line children can be rendered via `adytum formats render`; `.p` is identified (opaque format, metadata only) | file-level inspection |
| GUI / IDE | Out of scope | unsupported |
| `#` comment dialect | Avoids accepting code MATLAB rejects | diff |
| `bessely` non-integer order | Fractional-order Bessel Y is not targeted in 1.x; raises `Adytum:Unsupported` (integer orders use series/asymptotic + recurrence); `x <= 0` raises `Adytum:InvalidArgument` | deliberate | RT-10b |



## Callback/cleanup foundation: `onCleanup` + `timer` (2027-01-02)

| Function | MATLAB signature / behavior | Adytum implementation | Supported types / limits | Intentional differences | Status | Date |
|---|---|---|---|---|---|---|
| `onCleanup` | `c = onCleanup(fn)`; handle object whose callback runs once when `c` is deleted, cleared, or the owning function returns | `stdlib/onCleanup.m` defines `classdef onCleanup < handle`; `delete(c)`, `clear c`, `clear all`/`clear variables` and function-return scope cleanup invoke the callback once; repeat `delete` is a no-op; `fn` may be a function handle, callable object, or nonempty char/string expression | exactly one callback argument; invalid type/arity or empty expression → `Adytum:InvalidArgument`; explicit `delete` callback failure → `Adytum:CallbackError` (wrapping original identifier/message); automatic cleanup failures are reported as warnings (`last_warning` + `warning:` output) without aborting or panicking; no background thread/service | **Headless**: cleanup is tied to VM `clear` and function-return scope cleanup; automatic cleanup only applies to handle objects whose class defines a `delete` method. Workspace overwrite of a variable does not trigger cleanup; untracked temporaries/discarded return values are not guaranteed to be cleaned. | deliberate | 2027-01-02 |
| `timer` | `t = timer('Name',value,...)`; properties `Name`, `Period`, `StartFcn`, `StopFcn`, `TimerFcn`, `ExecutionMode`, `TasksToExecute`, `TasksExecuted`, `Running`; methods `start(t)`, `stop(t)`, `wait(t)`, `delete(t)`, `disp(t)` | `stdlib/timer.m` defines `classdef timer < handle`; `start` synchronously runs `StartFcn`, then `TimerFcn` once per task, then `StopFcn`, after which `TasksExecuted` equals the completed count and `Running` is false; `wait` starts when not running and never executed; `stop` clears `Running` so the loop terminates before the next task; `delete` is idempotent and does not run callbacks; `Period` is recorded only (no sleep) | `Name` nonempty text; `Period` positive finite real scalar (default 1); `ExecutionMode` one of `singleShot`/`fixedRate`/`fixedDelay`/`alignToNow` (default `singleShot`); `TasksToExecute` integer scalar 1..1000 (default 1); callbacks empty or function handle/callable object/nonempty char/string; invalid name/value pairs or params → `Adytum:InvalidArgument`; callback failure → `Adytum:CallbackError`, `Running` reset and `StopFcn` attempted; `start` while running/deleted → `Adytum:InvalidOperation` | **Headless, synchronous and bounded**: no threads, wall-clock scheduling, or real waits; `start`/`wait` block only while executing callbacks synchronously; `Period` and `ExecutionMode` affect no timing; `TasksToExecute` capped at 1000; `delete` never invokes `StopFcn`. | deliberate | 2027-01-02 |

## Web and XML IO: `webread`/`websave`/`urlread`/`urlwrite` + `xmlread`/`xmlwrite` (2027-01-02)

| Function | MATLAB signature / behavior | Adytum implementation | Supported types / limits | Intentional differences | Status | Date |
|---|---|---|---|---|---|---|
| `webread` | `data = webread(url)`; `data = webread(url,Name,Value,...)`; fetch text/JSON from `http://`, `https://`, `file://` | `crates/adytum-builtins/src/web.rs`: pure-Rust `ureq` 3 (rustls, gzip) HTTP client and local file loader; auto `jsondecode` when Content-Type or extension is JSON; decodes BOM/UTF-8/UTF-16/latin1/Windows-1252 text | GET only; at most 8 MiB body; connect/read/global timeout capped at 10 s; options `Timeout`, `UserAgent`, `HeaderFields`, `ContentType`/`MediaType`; invalid scheme/argument → `Adytum:InvalidArgument`; network/HTTP/IO failure → `Adytum:Runtime`; non-2xx responses raise an error | **Self-developed stack**: no Java/OS HTTP engine; HTTPS uses bundled rustls roots; body cap, redirect cap (5) and 10 s timeout are intentional bounded-resource limits; only GET is supported (no POST/form upload); JSON decoding follows Adytum `jsondecode` struct/array layout | deliberate | 2027-01-02 |
| `websave` | `filename = websave(filename,url,...)`; download URL body to `filename` and return the saved path | `crates/adytum-builtins/src/web.rs`: reuses the same bounded HTTP/file fetch and writes raw bytes; creates/overwrites `filename` | Same protocols, 8 MiB body cap and 10 s timeout; returns char path; write or fetch failure → `Adytum:Runtime`; invalid arguments → `Adytum:InvalidArgument` | **Self-developed stack** and same GET-only/bounded-resource limits as `webread`; does not return HTTP headers or a status code; saved bytes are raw (no text transcoding) | deliberate | 2027-01-02 |
| `urlread` | `[str,status] = urlread(url)`; legacy text fetch returning body and `1` on success, `0` on failure | `crates/adytum-builtins/src/web.rs`: validates scheme first (`Adytum:InvalidArgument` for unsupported schemes), fetches through the same bounded client and returns `{body, logical(status)}` | Same protocols, 8 MiB cap and 10 s timeout; textual decoding and JSON auto-decode as in `webread`; non-argument fetch failures return `''` and `0` rather than throwing | **Legacy compatibility alias**: status is a logical scalar; unlike MATLAB's historical `urlread`, this implementation has no `'Timeout'`/`'UserAgent'` legacy option parsing beyond the shared name-value handling and treats transport errors as `status=0` (scheme errors still throw) | deliberate | 2027-01-02 |
| `urlwrite` | `[filename,status] = urlwrite(url,filename)`; legacy download returning saved path and `1` on success, `0` on failure | `crates/adytum-builtins/src/web.rs`: validates scheme, reuses bounded fetch/write and returns `{path, logical(status)}` | Same protocols, 8 MiB cap and 10 s timeout; non-argument fetch/write failures return `''` and `0`; invalid scheme or arguments throw | **Legacy compatibility alias**: GET-only and bounded; no HTTP method options; transport failures surface as `status=0` instead of an exception | deliberate | 2027-01-02 |
| `xmlread` | `doc = xmlread(filename)` or `doc = xmlread(str)`; parse XML into a document object | `crates/adytum-builtins/src/xml.rs`: pure-Rust `quick-xml` 0.36 parser into an Adytum struct DOM with fields `Name`, `Attributes`, `Children`, `Text`; ignores XML declarations, comments, processing instructions and DOCTYPE | Reads a file (16 MiB cap) or an inline XML string; attributes are a scalar struct in source order (empty scalar struct when absent); children are a 1xN struct array (empty 0x0 struct array); entity references and CDATA are decoded into text; malformed XML → `Adytum:InvalidArgument` (inline) or `Adytum:InvalidFileId` (file); missing file → `Adytum:InvalidFileId`; size limit exceeded → `Adytum:InvalidFileId` | **Self-developed struct DOM**, not MATLAB's Java `org.w3c.dom` document/`DocumentBuilder` object; no namespace prefix resolution beyond literal names, no DTD validation, no XPath/DOM mutation methods; 16 MiB file cap and node/text limits are intentional | deliberate | 2027-01-02 |
| `xmlwrite` | `xmlwrite(filename,doc)` writes XML and returns `filename`; `s = xmlwrite(doc)` returns an XML string | `crates/adytum-builtins/src/xml.rs`: serializes the struct DOM (`Name`/`Attributes`/`Children`/`Text`, struct-array or cell children) with XML text/attribute escaping | UTF-8 output without an XML declaration; validates element/attribute names; supports nested elements, self-closing empty elements, mock text and escaped attribute values; accepts only Adytum struct DOM nodes; malformed document → `Adytum:InvalidArgument`; file write failure → `Adytum:Runtime` | **Self-developed struct DOM writer**: only the Adytum DOM layout is accepted (no Java DOM or arbitrary structs); output has no XML declaration/indentation and preserves parsed attribute case/order; round-trip is structurally consistent after whitespace normalization | deliberate | 2027-01-02 |

## Unsupported (non-target, 1.x)

Declared non-target by RT-10a (`scripts/api_gap.py`, N class). Each entry lists
the reason and the supported alternative; the runtime keeps returning
`Adytum:Undefined` (or `exist() == 0`) for these names.

| Name | Reason | Alternative |
|---|---|---|
| `uifigure`, `appdesigner`, `uibutton`, `uidropdown`, `uitable` | interactive GUI toolkit is out of scope | scripts + `saveas` figures |
| `batch`, `distributed`, `gcp`, `parfeval` | no distributed/parallel runtime (parfor is sequential; true-parallel `parfor` is N per RT-08c2) | ordinary loops / `parfor` (sequential) |
| `datastore`, `tall`, `mapreduce` | no out-of-core data engine | `readtable` / `readcell` on files that fit in memory |
| `sym`, `syms`, `vpa`, `latex`, `matlabFunction` | symbolic math toolbox is out of scope | numeric methods (`fzero`, `integral`, `ode45` absent) |
| `ga`, `particleswarm`, `sim`, `open_system`, `set_param`, `get_param`, `compile`, `delay`, `transfer`, `matlabFunction` | Simulink / optimization toolbox models | `fminsearch`, `fmincon`, pure scripts |
| `videoinput` | video acquisition not targeted in 1.x | `imread`/`imfilter` / user code |
| `qz`, `gsvd` | generalized Schur/SVD decomposition not implemented in 1.x | `eig(A,B)`, `svd`, `svds` |
| `griddata` (linear) | linear scattered interpolation needs Delaunay triangulation (not implemented in 1.x); `griddata(...,'nearest')` works | `griddata(...,'nearest')`, `interp2` on a regular grid |

## How to add a row

1. Write a minimal self-authored `.m` case under `corpus/cases/<suite>/`.
2. Record the expected result with `adytum oracle record --suite <suite>` and
   commit the golden under `corpus/golden/<suite>/`.
3. Record the conclusion above with a date and the case path; all cases,
   goldens and notes are self-developed (MIT).

## Verified against the self-developed Track T goldens (2026-12-23)

All rows below are enforced by golden JSON files in `corpus/golden/{core,builtins,linalg}/`
and checked by `adytum oracle run --suite <name>`.

| Topic | MATLAB | Adytum | Status | Case |
|---|---|---|---|---|
| `^` associativity | Left: `2^3^2 == 64` | Same (left-assoc parser) | match | core/02 |
| `-2^2` | `-4` | Same | match | core/02 |
| `1/0`, `-1/0`, `0/0` | `Inf`, `-Inf`, `NaN` (real) | Same (real arithmetic path keeps imaginary zero) | match | core/04 |
| `NaN ~= NaN` | `true` | Same | match | core/05 |
| `round(2.5)`, `round(-2.5)` | `3`, `-3` | Same | match | core/06 |
| `mod`/`rem` signs | `mod(-1,3)=2`, `rem(-1,3)=-1` | Same | match | core/07 |
| `int8(120)+20` | saturates `127` | Same | match | core/08 |
| `int32(7)/2` | `4` (round half away) | Same | match | core/09 |
| `0:0.1:1` | 11 elements, last exactly 1 | Same | match | core/10 |
| `1:0:5`, `5:1` | empty | Same | match | core/12 |
| Integer/double/single/logical mixing | int wins over double, single over double, logical→double | Same | match | core/13 |
| `'` vs `.'` on complex | conjugate vs plain transpose | Same | match | core/15 |
| `double('ab')` | `[97 98]` | Same | match | core/17 |
| `''` size | `0x0` char | Same | match | core/59 |
| `sort` NaN placement | NaN last | Same | match | core/21 |
| `unique` orientation | row input → row | Same | match | core/23 |
| `find` orientation | row input → row | Same | match | core/24 |
| `A(mask)` orientation | row source → row | Same | match | core/38 |
| `min([])` | empty `0x0` | Same | match | core/25 |
| `sum([])` / `prod([])` | `0` / `1` | Same | match | core/27 |
| `A(3,4)=x` on 2x2 | grows to 3x4 zero-filled | Same | match | core/33 |
| `A(:,2)=[]` | deletes column | Same | match | core/35 |
| `[true]&[true]` etc. | logical result | Same | match | core/50 |
| Implicit expansion `[1;2]+[10 20]` | 2x2 | Same | match | core/53 |
| `cumsum` on row | running along row | Same | match | builtins/12 |
| `circshift([1 2 3 4],1)` | `[4 1 2 3]` | Same | match | builtins/25 |
| `primes(20)` shape | `1x8` row | Same | match | builtins/37 |
| `mat2str([1 2;3 4])` | `"[1 2;3 4]"` (no space after `;`) | Same | match | builtins/47 |
| `[numeric, char]` concat | char wins (`char` result) | Same | match | builtins/48 |
| `[int32, uint8, double]` concat | int32 result | Same (first integer kind wins) | match | builtins/61 |
| `fieldnames` shape | column cell `n×1` | Same | match | builtins/54 |
| `cellfun` uniform scalar output | typed array (double/logical/char) | Same | match | builtins/51, 60 |
| `cellfun(...,'UniformOutput',false)` | cell array | Same | match | builtins/52 |
| `lu` two-output form | `L*U == A` (permuted L) | Same | match | linalg/20 |
| `lu` three-output form | `L*U == P*A` | Same | match | linalg/20 (case 69 builtins) |
| `magic(4)` | Dürer square | Same | match | linalg/08 |
| `A\b` square / overdetermined / underdetermined | LU / QR least squares / min-norm via pinv | Same | match | linalg/01, 32, 34 |
| `rank(magic(4))` | `3` | Same (SVD tolerance `eps·max(m,n)·σmax`) | match | linalg/08 |
| `eig` Hermitian | real eigenvalues, orthonormal vectors | Same (Jacobi) | match | linalg/22, 24 |
| `eig` general 2x2 rotation | `±i` | Same (Hessenberg + shifted QR) | match | linalg/25 |
| `eig` general n×n (non-symmetric) | eigenvalues to machine precision; `[V,D]` residual-checked | 已修（RT-01a/01b）：balanced complex shifted QR + LU inverse iteration（SVD/Rayleigh 回退），`Adytum:NumericalFailure` 超残差 | match | linalg/25, 27, 32, 33 |
| `roots(p)` / `poly(A)` | roots 误差 <1e-10（重根 <1e-6）；charpoly 首项 1 | 已修（RT-01c）：companion（带 balance 的 eig）+ Newton 抛光 + 共轭配对；`poly(A)` 走 Hessenberg `charpoly` 递推 | match | linalg/28, 29, 30 |
| `sqrtm(A)` general | ‖S²−A‖_F ≤ 1e-8·‖A‖_F，主分支（负实特征值给复主根） | 已修（RT-01d）：Higham 缩放复 Denman–Beavers + 残差校验 + 特征分解回退；奇异/亏损 → `Adytum:NumericalFailure` | match | linalg/31 |
| `eig(A,B)` generalized / `nargout>=3` | unsupported | clear error `Adytum:Unsupported` (no silent single-arg fallback) | deliberate | RT-01b |
| `sqrtm` general | principal square root; singular/defective input (e.g. `[0 1;0 0]`) | throws `Adytum:NumericalFailure` (no silent wrong value) | deliberate | RT-01d |
| `containers.Map` | `keys`/`values`/`isKey`/`remove`/`removeKey`/`Count`/`length`/`isempty`/subsref/subsasgn | `KeyType`/`ValueType` 属性不支持（未实现）；`isprop` 对 struct 返回 false（仅类对象查属性） | deliberate | RT-04d |
| `shading`/`lighting`/`view` | 接受调用不报错 | 存为 no-op（3D 表面着色/光照/相机设置不实现，见 RT-07f） | deliberate | RT-07f |
| `cylinder(r,n)` | 返回 `[X,Y,Z]` | 标量 r 为 2 行（z=0/1）×（n+1）列；向量 r 每元素一行 | deliberate | RT-07f |
| `colormap('parula')` | 映射到自研 `adytum` 色表 | 颜色与 MATLAB parula 非逐位对齐；支持 `adytum`/`gray`/`hot`/`jet`/`parula` | deliberate | RT-07d |
| `duration`（typed struct `{Seconds}`） | `class`/`isa`/算术/`Minutes·Hours·Days` 计算属性 | 显示为自定规则：`<60s → "N sec"`、`<3600 → "N min"`、`<86400 → "N hr"`、否则 `"N days"`（`NaN → "NaN"`）；`calendarDuration` 仅判定与 `Months/Days` 字段（日历算术见 RT-04c） | deliberate | RT-04a |
| complex into `single` target | promoted to complex double | `single` array becomes `Value::Complex` on complex assignment; int targets raise `Adytum:InvalidArgument` | deliberate | RT-02e |
| `svd` values/reconstruction | descending singular values | Same (one-sided Jacobi) | match | linalg/27, 28 |
| `withtol` | Simulink tolerance comparator (external, not in MATLAB) | 容差比较属性封装：标量 struct `{Value,Tol}`，`tol` 缺省 0，负值/非数值抛 `Adytum:InvalidArgument`；仅存储 Value/Tol，不实现 Simulink 比较语义（`exist=2`） | deliberate | — |
| `matfile` | `matlab.io.MatFile` dynamic-property object | 自研 struct 封装 `Properties.Source` 与 `matfile_read`/`matfile_write` 辅助函数（`-append` 追加保存）；不支持 `m.x` 动态属性读写（`exist=2`） | deliberate | — |

### Documented differences (outside golden corpus)

| Topic | MATLAB | Adytum | Reason |
|---|---|---|---|
| `func2str(@(x) x .^ 2 + 1)` | normalises spacing (`@(x) x .^ 2 + 1`) | returns the anonymous function's source text as written (`@(x) x.^2 + 1`) | whitespace-preserving text stored at parse time; differs only in source spacing |
| `str2func('@(x) ...')` | compiles an anonymous function | same (VM compiles the expression) | match |

| Topic | Other dialect | Adytum | Reason |
|---|---|---|---|
| `A\b` with exactly singular square `A` | warning, returns an arbitrary finite solution | runtime error `Adytum:SingularMatrix` | deterministic error semantics; case `linalg/38_singular_error` was removed from Track T |
| `#` line comments | accepted | lexer error A101 | not valid MATLAB; dialect rejected by design |
| `!=`, `**`, `endif`, `+=`, `for [a,b]=` | accepted by some dialects | syntax error | not MATLAB syntax; rejected by design |
| Reserved words as identifiers (`properties`, `methods` as parameter/function names) | accepted | syntax error | keeps MATLAB keyword set |
| `error('msg')` identifier | `MATLAB:...` | `Adytum:Error` | self-developed identifier namespace (`Adytum:*`) |

### Error identifier namespace

Adytum uses `Adytum:*` runtime identifiers (`Adytum:UndefinedFunction`,
`Adytum:UndefinedVariable`, `Adytum:InvalidArgument`, `Adytum:Error`, ...).
User-defined identifiers (`error('myid:x', ...)`) are preserved verbatim.
Error cases in the self-developed Track T corpus compare identifiers directly.

### Corpus origin (自研语料)

All cases (`corpus/cases/`), goldens (`corpus/golden/`), manifests and
generators are authored in this repository under MIT. No external runtime,
third-party test suite or foreign corpus is used; see `corpus/sources.json`
and `docs/corpus-sampling.md`.

## `arguments` blocks (implemented scope, 2026-12-20)

- Positional parameter entries are parsed: `name`, optional size parentheses
  (parsed and ignored), optional class name, optional `= default` expression.
- At function entry, missing positional parameters take their default
  expression (evaluated in the function scope) and declared class names are
  checked at runtime (`double/single/logical/char/numeric/struct/cell/
  function_handle/int*/uint*`; unknown class names are accepted).
- Name-value struct entries (`opts.Scale`) are bound from `'Scale', value`
  call pairs, defaults are applied, unknown names error, and duplicates
  are rejected (`Adytum:InvalidArguments`).
- Size validators in parentheses (`x (1,1) double`) are enforced at runtime.
- Errors: `Adytum:InvalidArgument` ("Invalid argument 'x': expected double,
  got char") and `Adytum:NotEnoughInputs` for parameters without defaults.


## Nested functions

- Nested `function` definitions inside a function body are parsed, compiled
  into the unit function table, and share the parent workspace: outer
  variables are visible inside the nested function and assignments write
  back to the parent (`FunctionHandle::Nested` with a shared workspace).


## `.mat` I/O scope (M6 start, 2026-12-20)

- `adytum-mat` reads/writes MAT Level 5 (v5/v6) **uncompressed** files:
  double (real/complex), single, int8/16/32/64, uint8/16/32/64, logical,
  char (UTF-16; reads miUTF8/miUTF16/miUTF32/miUINT16/miUINT8), cell, struct;
  little-endian only; both standard and small-data-element tags are read,
  small format is written for payloads ≤ 4 bytes.
- MAT Level 5 read/write is verified by self-developed round-trip cases in
  `corpus/cases/io/` and `adytum-mat` unit tests (including a hand-built
  big-endian fixture).
- Reading and writing `miCOMPRESSED` elements (zlib, MATLAB `-v7` default)
  is supported via `flate2` (pure-Rust backend); `save` defaults to v7.
- `-v7.3` (HDF5) files are read and written through `adytum-mat73`
  (hdf5-pure, pure Rust): `load` detects the HDF5 signature (offset 0 or 512)
  and routes there; `save(file, ..., '-v7.3')` writes v7.3, verified by
  self-developed round-trip tests (including struct field order
  preservation and nested structs/cells). Big-endian MAT files are read
  (endian-aware Reader, tested with a hand-built big-endian fixture).
- `save(file, names...)` writes selected variables (bare `save(file)` writes
  all workspace variables); the default format is compressed MAT v7
  (`miCOMPRESSED`, matching MATLAB R2020a+), `-v6`/`-v5` write the
  uncompressed Level 5 layout, `-v7.3` writes HDF5, `-ascii` writes text; `load(file)` assigns into the workspace and, when
  assigned (`s = load(file)`), also returns the struct of variables — unlike
  MATLAB, Adytum assigns the variables in that form too.
- VM: a dotted name whose root is a workspace variable (`s.b`, `s.b(2)`)
  resolves as field access/indexing rather than a package call.

## Final completions (2026-12-21, updated)

- Nested functions share their parent workspace via copy-in/copy-out of local
  variables; a nested function that assigns `a = a + 1` updates the parent's
  `a`. A nested function handle that escapes keeps its captured workspace
  alive (`FunctionHandle::Nested` with a shared `Arc<Mutex<...>>`), so
  closures keep state across calls after the parent returns.
- `classdef`: value **and handle** classes (handle objects share `Arc`-backed
  fields; value objects copy on write), single inheritance (`classdef Child <
  Parent`, inherited properties/methods via the superclass chain),
  `properties` with literal defaults evaluated at construction,
  `subsref`/`subsasgn` overloads for `()`/`{}` indexing, static methods
  (`methods (Static)`), `obj@Parent(args)` superclass constructor calls,
  `class`/`isa`/`methods`/`properties`/`superclass` introspection, and
  standalone class files (`pt.m` on the path) plus package classes
  (`+pkg/Class.m`). `events` blocks support `addlistener`/`notify`; `enumeration` blocks
  produce constant singleton instances (`Color.Red` with `Name` property,
  `class`/`isa`/`isequal` support — see `lang/36-38`); `Access`/`GetAccess`/`SetAccess` = private/protected are enforced
  with `Adytum:AccessViolation` (see below).
- `arguments` blocks: positional defaults, class and size validators,
  `{mustBe...}` validator lists, name-value structs with defaults,
  case-insensitive names and unknown-name errors. `Dependent` properties
  call `get.Name`/`set.Name` accessors on read/write; `Constant` blocks writes
  outside the class; `Access`/`GetAccess`/`SetAccess` = private/protected are
  enforced with `Adytum:AccessViolation`.
- `sscanf`/`fscanf` parse `%d %f %g %s %c %%` with widths and literal
  separators; multiple conversions are returned as multiple values
  (`[a,b,c] = sscanf(...)`).
- `.mat`: v5/v6 uncompressed read/write, `miCOMPRESSED` read/write (zlib),
  big-endian read, `miSPARSE`, and v7.3 (HDF5) read/write via pure-Rust
  `hdf5-pure`; `-ascii` text save/load. Struct fields keep file order on v7.3
  read (`serde_json` preserve_order).
- `string`: double-quoted literals, `+` concatenation, `==`/`~=`, element
  indexing/assignment (`s(2)`, `s(2) = "x"`), `contains`, `startsWith`,
  `endsWith`, `replace`, `split`, `join`, `strlength`, `extractBetween`,
  `string`, `char`, `isstring`. In `.mat` files string arrays are stored as a
  1x1 marker struct (`__adytum_class__='string'`, `__adytum_dims__`,
  `__adytum_data__`) so Adytum round-trips them; external tools see a struct
  (MATLAB uses the MCOS format instead).
- `table`: `table(name, value, ...)`, dot column access/assignment,
  `t(rows, cols)` subset read/write, `istable`, `height`, `width`, display.
- GUI, Simulink, GPU and `-v7.3` writing to older MATLAB are out of scope or
  covered by ADRs 0011/0012.


## Sparse matrices (implemented subset, 2026-12-21)

- `Value::Sparse` stores compressed sparse columns (CSC) with real and
  imaginary parts (`adytum-core::SparseArray`): `nnz`, `numel`, `density`,
  `get`, `to_dense`, `from_dense`, `transpose`, `scale`, triplet construction
  with duplicate summing and zero dropping.
- Builtins: `sparse` (dense conversion, `sparse(m,n)`, `sparse(i,j,v,m,n)`),
  `speye`, `spdiags`, `full`, `issparse`, `nonzeros`; `nnz`, `size`, `numel`,
  `length`, `find`, `nonzeros` work through the densifying helpers.
- Arithmetic (`+ - * /` etc.) and indexing on sparse values currently
  densify to the dense kernels (correct results; no sparse-specific
  performance yet). `'`/`.'` transpose stays sparse.
- `.mat` `miSPARSE` read/write implemented (ir/jc/pr + pi, nzmax written);
  verified by self-developed round-trip cases in `corpus/cases/io/`.
- Track T `sparse` suite: 12/12 matched.
- Not yet: sparse indexing returning sparse slices, sparse `\` direct solver,
  `nnz` fast path, sparse display of full matrix text.


## `load` assignment semantics (2026-12-21)

`load(file)` assigns the file's variables into the workspace. When the result
is assigned (`s = load(file)`), MATLAB returns a struct and does *not*
assign the variables; Adytum returns the struct **and** assigns the variables
as well (architectural limitation of the shared call path, documented here as
a deliberate difference).


## Debugger and interaction (intentionally not supported)

- `keyboard`, `dbstop`, `dbstep`, `dbcont` are not implemented: the CLI is
  non-interactive by design and the REPL (`adytum repl`) covers interactive use.
  `dbstack` returns a minimal struct for the current frame.
- `eval` runs in the current workspace with no re-entrancy guard beyond the
  VM call stack; `evalc` captures console output and returns it as char.
- Workspace helpers: `who`/`whos` list variables, `format short|long` sets
  display precision (`disp` follows), and `clc`/`more`/`echo`/`diary`/`pause`/
  `beep` are accepted (mostly no-ops in a headless runtime).

## Data I/O scope (2026-12-26)

- Text CSV/TSV: `readmatrix`/`writematrix` and `readtable`/`writetable` in
  `stdlib/` handle delimiters, optional header rows and numeric/char columns.
  Non-numeric entries in a numeric column become `NaN`.
- `.xlsx`: a self-authored single-sheet writer/reader (`xlsxwrite`/`xlsxread`
  in `adytum-builtins`, zip + SpreadsheetML XML) is used by `readmatrix` and
  `writematrix` when the path ends in `.xlsx`.
- Legacy binary `.xls` files are explicitly **unsupported**.
- JSON: `jsonencode`/`jsondecode` use serde_json; complex values and class
  objects are rejected with `Adytum:Unsupported`.

## Graphics (2026-12-26)

- `figure`, `gcf`, `clf`, `plot`, `scatter`, `bar`, `hist`, `subplot`,
  `hold`, `grid`, `title`, `xlabel`, `ylabel`, `legend`, `axis`, `xlim`,
  `ylim` maintain an in-process figure/axes state: multiple figures, each
  with one or more axes (`subplot(m,n,k)`), multi-line/scatter/bar hist
  series, six line colours, legends and axis-limit overrides.
- `plot3(x,y,z)`, `surf(Z)` and `mesh(Z)` draw 3D data as wireframes using a
  simple axonometric projection (u = x - 0.5z, v = y - 0.4z) in the same
  SVG/PNG renderers.
- `saveas('file.pdf')` / `print` writes a minimal self-authored PDF 1.4
  (one 640x480 page, Helvetica text; non-ASCII glyphs become `?`). `sgtitle(t)` sets a figure-level title; `gca()` returns
  a minimal axes handle struct (Type/Title/XLabel/YLabel/Children/XLim/YLim).
- `saveas` / `print` render the current figure to `.svg` (with title and
  axis labels) or `.png` (RGB, axes, grid and data polylines; text labels
  are in the SVG output). Both renderers are self-authored in
  `adytum-builtins::graphics` (PNG via `flate2`, no external graphics
  library).
- Interactive GUI windows, interactive zoom/pan, and rich figure objects
  (`Line`, `Axes` handles) are not implemented (ADR 0016).
- Export devices: `.png`, `.svg`, `.pdf`, `.eps` (`print(...,'-deps')`),
  alias `exportgraphics`. EPS is a minimal PostScript text export whose
  first line is `%!PS-Adobe-3.0 EPSF-3.0`.
- Track T cases: `io/29-31`.

## Sparse arithmetic (2026-12-26)

- `+`, `-`, matrix `*` and scalar multiplication on sparse operands stay in
  CSC form (self-authored kernels in `adytum-vm::sparse_binary_op`);
  `issparse(S*S)` is true and zero entries are dropped after cancellation.
- `nnz`, `nonzeros`, `full`, `sparse`, `speye`, `spdiags` and transpose work
  through CSC kernels. Indexed assignment `S(i,j) = v` stays sparse (CSC
  triplet rebuild), zero values delete entries, and out-of-range subscripts
  grow the matrix. Sparse slicing reads and sparse `\` still densify
  (documented limitation).
- Track T cases: `sparse/13-27`.

## Diagnostics (2026-12-27)

- Syntax errors and runtime errors carry a source location. The CLI prints
  `file.m:<line>:<col>: <message>` (1-based line/column) for scripts and
  `eval:<line>:<col>: <message>` for `adytum eval`.
- Runtime locations come from a statement-start span map in each compiled
  function (remapped by the constant-folding/dead-code pass); errors raised
  inside a loaded function keep that function's unit name and offset.

## GPU fallback (A-73, 2026-12-27; decision 2026-12-28)

There is no GPU backend in 1.x: GPU is **CPU simulation only** (results
identical, no acceleration) — a permanent 1.x decision (ADR 0015). `gpuArray(x)`/`gather(x)` return the input
unchanged, `isgpuarray(x)` is false, `gpuDeviceCount()` returns 0,
`gpuDevice()` returns a simulated device struct
(`Name='Adytum CPU fallback'`, `AvailableMemory=0`, `TotalMemory=0`,
`Simulated=true`), and `arrayfun` over `gpuArray` values works as on plain
arrays (`class(gpuArray(1))` is `double`, not `gpuArray` — a deliberate
difference). Track T cases: `builtins/102-103`, `gpu/01-06`.

## `datetime` comparison and subtraction (2026-12-27)

`datetime` structs (fields Year/Month/Day/Hour/Minute/Second) compare with
`< <= > >= == ~=` by serial date value; `d2 - d1` yields a duration struct
`Seconds`. `datetime(s, 'TimeZone', tz)` stores a `TimeZone` field (default `UTC`).
`datetime(cellstr)` yields a struct array; `sort(d)` / `sort(d,'descend')`
orders datetime struct arrays by serial date. `tzoffset(d)` returns the fixed
UTC offset (duration struct `Seconds`) for the stored `TimeZone` (UTC/GMT/
London 0, Berlin 3600, Shanghai 28800, Tokyo 32400, Kolkata 19800,
New York -18000, Los Angeles -28800; no DST). Track T cases: `builtins/100-101`.

## Table aggregation (2026-12-27)

`groupsummary(T, groupvars, method)` groups table rows by one or more
variables and aggregates the remaining numeric columns with `sum`, `mean`,
`max`, `min`, `median`, `std` or `count`; the output keeps the group columns
and adds `<method>_<column>` columns (first-occurrence group order).
Track T cases: `table/07-08`, `io/41-42` (plot3/surf).

## Table joins (2026-12-27)

`innerjoin(A, B)` / `outerjoin(A, B)` join two tables on all shared variable
names (at least one key required). Inner join keeps matching keys; outer join
keeps all keys from both tables (first-appearance order, A before B) filling
missing numeric cells with `NaN` and text cells with `''`. Colliding
non-key column names from B are suffixed `_B`. Track T cases:
`table/09-10`. `rowfun(fn, T)` applies `fn` to each table row
(columns passed as separate arguments) and returns a column vector
(`table/11`).

## JIT switch (A-15, 2026-12-28)

JIT-eligible scalar ops include `+ - * /`, comparisons, `&`/`|` (logical and/or),
uplus (`+x`), `~` (logical not), `for` ranges and the scalar builtins
`abs`/`sqrt`/`floor`/`ceil`/`min`/`max` plus math builtins `sin cos tan
asin acos atan exp log log10 log2 sinh cosh tanh round fix sign mod rem atan2
hypot power isnan isinf isfinite` (via libm-wrapper imports) plus
`length`/`numel` on scalars (constant 1) and `sum`/`prod`/`mean` (identity)
/ `any`/`all` (nonzero) on scalars. `ADYTUM_JIT=0` (or `off`/`false`/`no`) or the CLI flag `adytum --jit off ...`
disables the Cranelift JIT and runs everything on the VM.
`scripts/jit_consistency.sh` verifies that both paths agree (`bench perf`
verdict flags, oracle core/builtins/linalg/toolbox verdicts, `jit_cases_passed=0`). Results are
bit-identical either way; `bench --suite smoke --json` reports
`jit_cases_passed = 0` when disabled and `7` by default
(`jit.scalar_chain`, `jit.for_range`, `jit.while_loop`, `jit.branch`,
`jit.math_builtins`, `jit.array_sum`, `jit.recursion`).

The array tier (`adytum_jit::compile_arrays`) compiles functions whose
parameters are real double arrays (1-D/2-D): `CallOrIndex` reads a linear
index `A(i)`, `IndexWriteVar` writes `A(i) = v` in place on a private copy of
the argument (value semantics preserved), `numel`/`length` return the slot
length, and scalar loops/branches work as in the scalar tier. `JitSlot`s
carry `kind` (scalar/array), scalar value, data pointer and length; an
out-of-bounds index or a mismatched runtime kind deopts to the VM
(`run_slots` returns non-zero).

## Chinese localization (MB-12, 2026-12-28)

`ADYTUM_LANG=zh` (or a `zh*` `LANG`/`LC_ALL`) enables Chinese output:
syntax diagnostics append a Chinese hint (`A203: unclosed '['（未闭合的定界符）`),
`help <name>` prints a self-authored Chinese one-line summary for common
builtins, and `adytum --help` prints Chinese usage. Default output stays
English. All Chinese texts are written for this project.

## Single-threaded execution (parfor sequential; MB-02 decision, 2026-12-28)

Adytum 1.x is single-threaded: `parfor` parses and executes sequentially
(identical results to `for`), `maxNumCompThreads()` returns 1, and there is
no parallel thread pool or GPU compute backend. This is a documented decision
for 1.x (ADR 0017; see `docs/compat.md` GPU section for the GPU analogue).

## Interactive graphics window (MB-03 decision, 2026-12-28)

Adytum 1.x is headless: there is no interactive figure window (no `gui`
feature or `adytum-gui` crate; ADR 0016). `figure('Visible','off')` is
accepted (the figure is an in-memory object), `drawnow` is a no-op, and
figures are exported with `saveas`/`print` to SVG, PNG, PDF or EPS
(`-deps`), plus the `exportgraphics` alias. A GUI window is a documented
non-goal for 1.x (ADR 0016; `docs/manual/03-plotting.md`).

## datetime/categorical class reporting (MB-01, 2026-12-28)

`datetime` and `categorical` are still struct-backed values, but `class()`
reports `'datetime'` / `'categorical'` (and `isa(x,'datetime')` /
`isa(x,'categorical')` are true) when the struct carries the corresponding
fields (`Year..Second`; `Categories`+`Values`). Categorical `==`/`~=` compare elementwise with a string; datetime
comparisons, subtraction,
`sort`, `TimeZone` and `tzoffset` work on datetime structs.

## Display format switch (2026-12-28)

`format long` / `format short` toggle the VM display precision (15
significant digits vs the default 4 decimal digits). `disp` and auto-display
(`ans = ...`) both follow the current format.

## N-D indexing and complex assignment (2026-12-28)

Reads and writes with three or more subscripts (`Z(:,:,k)`, `Z(1,2,2) = v`)
work with column-major strides (N-D reads/writes in `index_read`/`index_write`).
Complex elements assigned through 2-D or N-D subscripts keep their imaginary
part (`A(1,2) = 1+2i`, `X(1,1,1) = 1+2i`). `fftn`/`ifftn` handle up to 3-D.

## Language builtins round 2 (MB2-02, 2026-12-29)

- `nargout` returns the number of outputs requested at the call site inside a
  function body (VM frame local, like `nargin`); `nargout(fh)` reports the
  declared parameter count of a function handle.
- `isobject` is true for classdef instances; `ishandle` is true for open
  figure handles and function handles; `isgraphics` only for figure handles.
- `dictionary`: classdef with `ks`/`vals` cell properties; `d(k) = v`, `d(k)`
  lookup, plus `keys`, `values`, `isKey`, `lookup`, `remove`, `numEntries`.
  Keys may be char/string or numeric (text-like keys compare by text).
- `timetable` minimal: struct with `Time` and `Data`; helpers `ttsort`,
  `retime` (nearest-neighbour resampling) and `synchronize` (union of times,
  NaN/'' fill; named columns kept, duplicate names suffixed `_2`).
- `readcell` (`xlsxread` → `num2cell`) and `sheetnames` (reads
  `xl/workbook.xml`, falling back to worksheet part names).
- `inputParser` (handle class): `addRequired` / `addOptional` /
  `addParameter` / `parse`, `Results` and `UsingDefaults`.
- `caldays` / `calmonths` / `calyears` return calendar-duration structs
  (`CalendarDuration`, `Months`, `Days`); `datetime ± cal…` shifts the date —
  month arithmetic clamps the day to the end of the month, then days are
  added.

## Table data helpers (RT-10b, 2026-12-30)

- `stack(T, vars, ...)`: defaults are indicator variable `Indicator` and data
  variable `Data` (`'IndicatorVariableName'` / `'NewDataVariableName'` rename
  them); stacked variables must be all numeric or all text.
- `unstack(S, var, data, ...)`: key rows are the remaining columns (sorted
  ascending), indicator names sorted ascending; `'NewVariableNames'` maps
  them to explicit names. `pivot` is a synonym wrapper for `unstack`.
- `mergevars(T, vars, 'NewVariableName', name)`: default name is the first
  merged variable; merged cells hold a numeric row vector (all-numeric) or a
  cell row. `splitvars(T, var, 'NewVariableNames', ...)` defaults to
  `var_1..var_k`.
- `standardizeMissing` / `isundefined`: numeric missing = `NaN`, text missing
  = empty char or `<missing>`; tables apply column-wise.
- `ordinal(x, levels)`: ordered categorical classdef object array (Categories/Values),
  one element per input value preserving input shape; `< <= > >=` compare
  category ranks; `issorted` not defined on ordinal.

## System / IO helpers (RT-10c, 2026-12-30)

- `system(cmd)` / `unix(cmd)`: runs `sh -c cmd` via the OS shell and returns
  `[status, stdout]` (numeric exit status; stderr ignored). **Security note**:
  as in MATLAB, a `.m` script can execute arbitrary shell commands; do not run
  untrusted scripts. No network access is performed by Adytum itself.
- `textscan(src, fmt, ...)`: supports `%f/%d/%n/%g` (numeric columns) and
  `%s/%q/%c` (cellstr columns), `'Delimiter'` (default space, or comma when
  the format contains a literal comma), `'HeaderLines'`, and
  `'MultipleDelimsAsOne'`. Unsupported specifiers raise
  `Adytum:InvalidArgument`. Fids read from the current position to EOF.
- `xlswrite(filename, A, sheet)`: writes a single-sheet numeric `.xlsx`
  through the same engine as `xlsxwrite`; the optional sheet name is ignored.

## Sound / frame / struct IO (RT-10c-2, 2026-12-30)

- `audioread(file)` / `[y, Fs] = audioread(file)`: WAV RIFF only (PCM 8/16/24-bit
  and IEEE float32; PCM 32-bit and non-WAV raise `Adytum:Unsupported`).
  Samples are normalized to [-1, 1]; channels are columns (interleaved WAV).
- `audiowrite(file, y, Fs, 'BitsPerSample', 16|24)`: writes PCM WAV (default 16).
- `readstruct(file, 'FileType', 'json')` / `writestruct(S, file, ...)`: JSON only
  (`jsondecode`/`jsonencode` mapping); XML is declared non-target (add to RT-10d
  N list) and raises `Adytum:Unsupported`.
- `getframe(gcf)`: struct with `cdata` (uint8 h x w x 3 RGB from the PNG
  renderer, top-down rows) and empty `colormap` (truecolor).


## R6 blind-test alignment (2026-12-31)

- Concatenation class precedence follows MATLAB: if any operand is `char`
  the result is `char` (`[1 'a']` -> `[1 97]` of class char); numeric+logical
  promotes to double. (The R6 probe expected double for `[1 'a']`; MATLAB
  semantics win and the difference is recorded in `docs/acceptance.md`.)
- `synchronize(A,B)` joins on the **union** of times (sorted) filling missing
  numeric values with `NaN` and text with `''`; columns from A and B are kept
  by name with a `_2` suffix on collision. (The R6 probe expected the
  intersection; MATLAB semantics win, recorded in `docs/acceptance.md`.)
- `fscanf` fills the output matrix column-major (`[1 2;3 4]` input -> `[1 3;2 4]`),
  matching MATLAB; `fwrite` writes the requested integer/float class;
  `fscanf`/`sscanf` support all conversions and explicit `size`.
- `rowfun`/`varfun` output tables: `rowfun` defaults to `Var1`, `varfun` to
  `sum_<var>`, both accept `OutputVariableNames`; `varfun` passes the
  column value (not a 1x1 table) and supports `GroupingVariables`.
- `categorical`: 2-D shapes are preserved, numeric input creates categories
  from unique values, row-cell input is columnized, missing values compare
  unequal and `ismissing`/`missing` handle categorical, string, table and
  datetime; `string(missing)` is `<missing>`, `strlength(missing)==0`.
- `timetable` requires equal variable lengths, defaults the data variable to
  `Var1`, and `ttsort` reorders every field; `table2cell`/`table2struct`
  unwrap cell columns; `sortrows` supports string columns and timetables.
- Regex: lookahead/lookbehind, backreferences and multi-output
  `regexp`/`regexpi`/`regexprep` (`start`/`end`/`tokenExtents`/`names`/`split`).
- Graphics: `delete`/`clf`/`hold on` update `Children`; `title` returns a
  text handle; `subplot`/`nexttile`/`tiledlayout` return handles; `ishandle`
  is false for deleted handles; `imwrite` validates `Quality` 0-100 and scales
  JPEG quantization tables; `imrotate` preserves the input class.
- Math: `gcd`/`lcm` broadcast arrays; `gammaln(Inf)=Inf`, `gamma` at negative
  integers is `Inf`; `gammaincinv(p,a)` argument order; `gammainc(...,'upper')`;
  `kurtosis` returns the biased fourth standardized moment by default (not
  excess; `flag=0` unbiased); `skewness` returns the biased third moment by
  default (`flag=0` unbiased); `quantile` handles `dim`
  and NaN omission; `trimmean` rounds the trim count; `smoothdata` supports
  method/window; `spline` returns a pp struct with two outputs; `xcorr` accepts
  one input; `legendre` returns `(n+1)`-vector for scalar `x` and supports
  `'sch'`/`'norm'`; `schur(...,'complex')`; `lu(...,'vector')` returns column
  permutation indices; `dec2bin`/`dec2hex` widths and vectors; `mat2str`
  precision and `'class'`; `num2str` preserves matrix shape; `strrep`/`strfind`
  support cell/string arrays; `upper`/`lower` keep char matrix shape.
- Tables: `readtable` handles `.xlsx`; `smoothdata`/`fillmissing`/`rmmissing`
  accept tables; `addcats`/`mergecats` support `Before`/`After` and 2-arg
  merge; `groupcounts` returns table counts; `Map` supports `KeyType`/`ValueType`;
  `datetime` parses ISO `T`/`Z` and converts `TimeZone`; `weekday` supports
  `'short'` and two outputs; `hour`/`minute`/`second` accept durations.
- Display/IO: `format` honors `%x/%X/%o`, `*` width/precision, skips empty
  numeric args and flattens string arrays; `eval` suppresses inner display and
  restores `ans`; `mfilename` reports the current function file; errors from
  local functions report the main file `file:line:col`; `error(struct)`
  unpacks identifier/message; `jsondecode` maps boolean arrays to logical
  columns; `dlmwrite` accepts name-value `'delimiter'`; `input()` parses
  numeric input; `cat` validates dimensions; `strfind`/`strrep` handle string
  arrays.
- Existing self-recorded goldens and corpus expectations updated for MATLAB
  semantics are recorded with old-value diagnosis and new-truth derivations in
  `docs/acceptance.md` (R6 section): `toolbox/40_kurtosis_uniform`,
  `toolbox/41_kurtosis_spike`, `builtins/189_timetable`,
  `table/timetable_retime`, `table/02_varfun`, `table/11_rowfun`,
  `toolbox2/05_expm_filter_legendre`, `toolbox2/matlab_gap_final`,
  `toolbox2/matlab_probability_batch`, `toolbox2/matlab_r5_e_datatypes`;
  existing golden source notes are preserved.

## R7 blind-test alignment (2027-01-01)

- `kurtosis` returns the biased fourth standardized moment by default
  (`flag=1`, not excess; `flag=0` unbiased), and `skewness` returns the
  biased third standardized moment by default (`flag=0` unbiased). (The R6
  probe expected excess kurtosis; MATLAB public semantics win and the
  old-value/new-truth derivation is recorded in `docs/acceptance.md`.)
- `gamma(Inf)=Inf`; `ismissing(datetime('NaT'))=1`; `double(string(missing))=NaN`;
  `rem(x,0)=NaN` while `mod(x,0)=x`; `asin`/`acos` outside `[-1,1]` return
  complex values; `nthroot` rejects negative inputs with even `n`;
  `sign(±Inf)=±1`; `xor` uses exclusive-or; empty `std`/`var`/`median`
  return `NaN`; `det` returns real `NaN` on NaN inputs and IEEE `±Inf` on
  Inf inputs; `datestr` supports `FFF` milliseconds.
- String/container classes: `double(string(missing))=NaN`; `count` accepts
  string patterns and scalar strings; `categorical` constructor maps
  `missing` to undefined; `mat2str` supports logical/char/complex and prints
  `Inf`; `sprintf`/`fprintf` honor flags/width/precision and `%s` numeric
  code conversion; `repmat`/`circshift`/`fliplr`/`flipud`/`sort`/`unique`/`cat`
  preserve char/logical/integer classes; `repmat` accepts cell/string;
  `abs`/`sum`/`min`/`max` preserve integer classes; `cell2mat` preserves char;
  `struct2cell` returns an N×1 column cell; `ones`/`zeros`/`eye` accept class
  names; `struct([])` is an empty struct; `isfield` accepts cell queries;
  string array literals accept `missing`; `unique(...,'rows')` and third
  output orientation follow MATLAB; `intersect`/`union`/`setdiff` accept
  cellstr; `isequal` compares numeric/logical/char values without requiring
  the same class (MATLAB public semantics).
- Tables/IO/graphics/scope: table brace `T{:,j}` keeps cell columns; MAT
  v5/v7 save/load round-trips tables via a marker struct; timetable
  `size`/`numel` agree with `height`/`width`; `fscanf` with an `Inf`
  dimension reads the full stream; xlsx write/read supports mixed cell
  sheets (headers + strings); `fopen` returns -1 on failure; `fread`
  supports `'*char'`; `xlabel`/`ylabel` and `get(gca,'XLabel'/'YLabel')`
  return Text handles; Line `XData`/`YData` and `get(h)` are supported;
  `findobj` finds graphics objects; `histogram` returns a Histogram handle
  with `Counts`; axes `XGrid`/`Box` are readable/writable; `tiledlayout`
  keeps existing axes/line handles valid; `assignin('base')`/`evalin('caller')`
  target the script/caller workspace; nested closure handles accept arguments;
  classdef `get.X`/`set.X` accessors work for ordinary and Dependent
  properties; `delete(listener)` unregisters listeners; `isa(obj,'handle')`
  and `superclass` recognize handle classes.
- CLI/display: `disp(char matrix)` prints row by row; `--jit` rejects invalid
  values with exit code 2; `bench --suite perf` reports consistent
  `cases_total`/`cases_passed`/`pass_rate`; `run script.m -- args` injects
  `varargin`.
- Sparse `norm`: MATLAB does not support `norm(X,2)` for sparse X and points
  to the Frobenius norm; Adytum defines `norm(sparse)`/`norm(sparse,'fro')`
  as the Frobenius norm (matching the R7 E01 probe expectation; recorded as a
  documented sparse usability extension).

## Control plotting/tuning batch (2027-01-01)

- `pzmap` draws poles (`x`) and zeros (`o`) on the complex plane in the
  headless figure and returns column-vector poles/zeros when outputs are
  requested; `tf`, `ss`, `zpk` and `pid` descriptors are accepted.
- `rlocus` evaluates closed-loop roots of `den + k*num` for explicit gains
  (default 200 log-spaced gains from 0) and plots the branches with open-loop
  poles/zeros when called without outputs.
- `bodeplot` plots magnitude in dB and unwrapped phase in degrees versus
  `log10(w)` on two headless subplots and returns a struct with `Type`,
  `Frequency`, `Magnitude`, `Phase` and `Figure`.
- `pidtune` is a self-authored loop-shaping tuner: P/PI/PID/PIDF controllers
  are designed to make `|G(jwc)C(jwc)| = 1` and `angle(G(jwc)C(jwc)) =
  -180 + PhaseMargin` at the selected crossover frequency. The PI phase is
  solved analytically; PID splits integral/derivative contributions with a
  0.25 rule; PIDF uses `Tf = 0.1/wc`. Auto crossover picks the plant gain
  crossover and moves to the nearest feasible frequency for the requested
  controller type.

## Statistics/signal/control batch (2027-01-01)

- `random` accepts the same distribution names/aliases and parameter order
  as `makedist` (or a `makedist` descriptor), optional trailing size
  arguments/vector, and samples via the inverse CDF of the distribution.
- `glmfit` supports normal (identity), binomial (logit, with proportion,
  count+`BinomialSize`, or N×2 `[successes trials]` responses) and Poisson
  (log) models by IRLS, returning coefficient, residual deviance and a stats
  struct with beta/dfe/s/sfit/covb/se/t/p/resid/fitted/dev.
- `kalman` supports continuous and discrete (`sys.Ts > 0`) state-space
  plants, scalar or matrix `Q`/`R`, and optional cross-covariance `N`; `kest`
  is an `ss` descriptor with inputs `[u; y]` and outputs `[yhat; xhat]`.
- `besself` constructs analog Bessel filters from the reverse Bessel
  polynomial (DC gain 1, `Wo` frequency scaling) with low-pass, high-pass,
  band-pass and band-stop transformations; numerator coefficients are padded
  to the denominator length.

## Plotting helpers batch (2027-01-01)

- `bubblechart`, `swarmchart`, `stackedplot` and `xregion` are headless
  stdlib helpers built on the existing graphics model.  Each returns a struct
  handle carrying its data fields (`XData`/`YData`/`SizeData`/`CData`,
  `Offsets`/`OriginalX`/`Width`, `Labels`/`NumAxes`/`Axes`, or
  `Value`/`YLimits`/`FaceColor`/`FaceAlpha`).  `swarmchart` uses a
  deterministic tie-spreading rule (only points sharing both x and y are
  offset symmetrically), and `xregion` preserves existing plotted content
  across the patch insertion.

## Toolbox round 11: `ellip`, `h5read`/`h5write` (2027-01-02)

| Function | MATLAB signature / behavior | Adytum implementation | Supported types / limits | Intentional differences | Status | Date |
|---|---|---|---|---|---|---|
| `ellip` | `[b,a] = ellip(n,Rp,Rs,Wp)` / `(...,ftype)` / `(...,'s')` | `stdlib/ellip.m`; Cauer prototype via AGM Jacobi elliptic functions + bilinear `bilinpoly`; analog low/high/band transforms | real scalar `n` integer 1–20, `Rp>0`, `Rs>Rp`, normalized `Wp` in `(0,1)` scalar or 2-element pair (or positive rad/s with `'s'`); `ftype` `'low'`/`'high'`/`'bandpass'`/`'bandstop'`; returns real row vectors `b,a` with `a(1)=1`; invalid args → `Adytum:InvalidArgument` | `stdlib/ellipj.m` has a known AGM recurrence bug; `ellip.m` uses its own verified local `ellip_J` rather than changing `ellipj.m` (which would alter existing goldens). Digital frequency is normalized to Nyquist=1 as in `butter`, not Hz unless `'s'` | deliberate | 2027-01-02 |
| `h5read` | `data = h5read(filename, dataset)` | VM internal builtin (`exist=5`) over pure-Rust `hdf5_pure` (`read_h5_dataset` in `adytum-mat73`); no system libhdf5 | `/x` or `x` (and nested `/g/x`); double/float → `double`, fixed-point/bitfield → `int64`, HDF5 enum or `MATLAB_class="logical"` → `logical`, fixed/vlen string → `char`; column-major `Value`; missing dataset → `Adytum:UndefinedVariable`, missing/unopenable file → `Adytum:InvalidFileId` | Complex/compound/opaque/reference datasets and object references are unsupported (`Adytum:InvalidFileId`); 1-D HDF5 shape `[n]` maps to `n×1` in Adytum; `8e6` element cap | deliberate | 2027-01-02 |
| `h5write` | `h5write(filename, dataset, data)` | VM internal builtin (`exist=5`) over `hdf5_pure` (`write_h5_dataset` in `adytum-mat73`); deletes/recreates only the named dataset so other datasets are preserved; repeated calls append datasets | `double`, `single` (stored as double), `int` (stored as int64), `logical` (u8 + `MATLAB_class="logical"`), `char`/`string` (vlen UTF-8 strings + `MATLAB_class="char"` for char); 2-D shape `[rows,cols]`; `8e6` element cap | Writes plain HDF5 datasets, not full MATLAB v7.3 compound/attribute layout; structs, cells, sparse and complex values are rejected with `Adytum:InvalidFileId`; cannot open files whose `hdf5_pure` representation is read-only (`Adytum:InvalidFileId`) | deliberate | 2027-01-02 |

## Toolbox round 12: `implay` + `VideoReader` (2027-01-02)

| Function | MATLAB signature / behavior | Adytum implementation | Supported types / limits | Intentional differences | Status | Date |
|---|---|---|---|---|---|---|
| `implay` | `h = implay(frames)` / `implay(frames, fps)`; image viewer with playback controls | `stdlib/implay.m` + `stdlib/implay_pack_frames.m` self-authored `classdef implay < handle` object with `Frames`, `CurrentFrame`, `FrameCount`, `FrameRate`, `IsOpen`; `step(h)` returns next frame (`[]` when exhausted/closed), `play(h)` consumes remaining frames and returns count, `close(h)` marks closed | numeric/logical `HxW` (1 frame), `HxWxT` grayscale, `HxWx3xT` RGB, or cell array of 2-D/3-D numeric/logical frames; `fps` positive finite scalar (default 30); ≤4096 frames, ≤4096 per side, ≤64M total pixels; illegal input → `Adytum:InvalidArgument` | **Headless**: no window, UI, timer or animation is created; playback is explicit via `step`/`play` and `CurrentFrame` advances on `step` only. `step` returns `[]` past the last frame instead of looping. `close` sets `IsOpen=false` but does not free the frame cache. | deliberate | 2027-01-02 |
| `VideoReader` / `videoReader` | `v = VideoReader(filename)`; properties `Width`, `Height`, `FrameRate`, `NumberOfFrames`, `Duration`, `Name`; `read(v,index)` / `read(v)`, `hasFrame(v)`, `getfile(v)` | `stdlib/VideoReader.m` (`classdef VideoReader < handle`), `stdlib/read.m`, `stdlib/hasFrame.m`, `stdlib/getfile.m`; VM builtin alias `videoReader` forwards to `VideoReader`; Rust backend `crates/adytum-builtins/src/video.rs` with `image` crate `gif` feature (MIT/Apache-2.0) and self-written bounded RIFF parser | animated GIF (full-canvas frames, average delay → `FrameRate`) and uncompressed RGB24 AVI (`BI_RGB`, 24 bpp, `'00db'`/`'00dc'` chunks, bottom-up DIB flip); returns `uint8` `HxWx3` frames; ≤256 MiB file, ≤4096×4096 per side, ≤4M pixels/frame, ≤4096 frames, ≤64M total pixels, ≤65536 RIFF chunks; unsupported/missing/corrupt containers → `Adytum:InvalidFileId` | Only GIF and uncompressed RGB24 AVI are decoded; compressed AVI (MJPEG/DIVX/H.264), MP4/MOV/WebM, audio streams and GIF sub-rectangle frames are rejected with `Adytum:InvalidFileId`. `videoReader` is a VM builtin alias (case-insensitive filesystems cannot host separate `VideoReader.m`/`videoReader.m`). Sequential `read(v)` advances the cursor, `read(v,index)` does not; `hasFrame(v)` checks the sequential cursor. `Name` is the file basename (no directory). No hardware decoder or window is used. | deliberate | 2027-01-02 |
