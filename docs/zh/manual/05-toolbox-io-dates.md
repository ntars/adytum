# 05 工具箱、IO 与日期（中文）

本章覆盖数学工具箱（统计/信号/图像/优化/特殊函数）、文件与格式 IO（`formats`）、
日期时间与日历、以及 `.mat/.mlx/.fig/.slx/.p` 的文件级处理。

## 1. 数学工具箱

### 1.1 统计

- 描述：`mean`、`median`、`mode`、`std`、`var`、`min`、`max`、`range`、`iqr`。
- 分位：`quantile`、`prctile`、`mad`、`trimmean`、`geomean`、`harmmean`。
- 滑窗：`movmean`、`movsum`、`movmedian`、`movmax`、`movmin`、`movprod`、`movvar`、`movstd`。
- 缺失：`nanmean`、`nanmedian`、`nanstd`、`nanvar`、`nanmax`、`nanmin`、`nansum`。
- 异常值：`isoutlier`、`rmoutliers`；`fillmissing`、`rmmissing`。
- 相关/协方差：`corr`、`corrcoef`、`cov`；`zscore`、`normalize`、`rescale`。
- 随机：`rand`、`randn`、`randperm`、`randsample`、`datasample`、`normrnd`、`exprnd`、`gamrnd`。
- 分布 CDF/PDF/逆：`normcdf/normpdf/norminv`、`tcdf/tpdf/tinv`、`fcdf/fpdf/finv`、
  `chi2cdf/chi2pdf/chi2inv`、`betainc/betainv`、`gammainc`、`expcdf/exppdf/expinv`、
  `poisscdf/poisspdf/poissinv`、`geocdf/geopdf/geoinv`、`unifcdf/unifpdf/unifinv`、
  `binocdf/binopdf/binoinv`。
- 检验：`ttest`、`ttest2`、`anova1`、`anova2`。
- 学习/建模：`pca`、`fitlm`、`kmeans`、`knnsearch`、`fitgmdist`、`lsqcurvefit`、`lsqnonlin`。

### 1.2 信号

- 窗：`hamming`、`hann`、`sawtooth`、`square`、`sinc`。
- 滤波：`filter`、`filtfilt`、`conv`、`conv2`、`fir1`、`freqz`。
- FFT：`fft`、`ifft`、`fft2`、`ifft2`、`fftn`、`ifftn`、`fftshift`、`ifftshift`。
- 频谱：`periodogram`、`pwelch`、`stft`、`spectrogram`。
- 其它：`hilbert`、`xcorr`、`resample`、`wavedec`（Haar）。
- `dct2`/`idct2`：DCT-II 变换。

### 1.3 图像

- 几何：`imcrop`、`imresize`、`imrotate`。
- 颜色：`rgb2gray`。
- 增强：`histeq`、`imadjust`、`graythresh`、`imnoise`。
- 滤波：`imfilter`、`medfilt2`、`filter2`、`fspecial`、`normxcorr2`。
- 二值/形态：`bwlabel`、`regionprops`、`strel`、`edge`。
- IO：`imread`、`imwrite`、`imshow`。

### 1.4 优化

- `fzero(f, x0)`：一元方程求根。
- `fminsearch(f, x0)`：Nelder-Mead 极小化。
- `fminbnd(f, a, b)`：一维有界极小化。
- `integral(f, a, b)`：数值积分。
- `lsqcurvefit`、`lsqnonlin`：Gauss-Newton 非线性最小二乘。
- `linprog`/`quadprog`/`intlinprog`/`fmincon` 未实现（见 §9）。

### 1.5 特殊函数

- `gamma`、`gammaln`、`gammainc`、`beta`、`betainc`、`betainv`、`erf`、`erfc`。
- `besselj(n, x)`、`legendre(n, x)`。
- `factorial`、`nchoosek`、`primes`、`isprime`、`factor`、`gcd`、`lcm`。
- `nthroot`、`power`、`hypot`、`expm1`、`log1p`。

## 2. 文件格式 IO：`adytum formats`

```sh
adytum formats inspect file.mat
adytum formats extract file.mlx -o outdir
adytum formats render file.fig out.svg
adytum formats disasm file.p
```

| 格式 | inspect | extract | 其它 |
|---|---|---|---|
| `.mlx` | ✓ | ✓（`code.m`、`outputs.json`、`images/`） | 读 zip 内 `matlab/document.xml` |
| `.fig` | ✓ | ✓（对象树 JSON + 属性） | `render` 出 PNG/SVG |
| `.slx` | ✓ | ✓（blocks/wires/params JSON） | 文件级，非语义求值 |
| `.p` | ✓ | — | `disasm` 头部/元数据/常量表 |
| `.mlapp`/`.app` | ✓ | ✓（若含 XML） | — |
| `.mat` | ✓（`adytum mat ls`） | — | `load`/`save` |

- 损坏/截断文件返回 `Adytum:FormatError: <fmt>: <reason>`，不 panic。
- `corpus/formats/` 下自建样本；`oracle run --suite formats` 15/15。

## 3. 日期与时间

### 3.1 datetime

```matlab
t = datetime('2026-03-15 10:20:30');
disp([t.Year, t.Month, t.Day, t.Hour, t.Minute, t.Second]);
```

- 字段：`Year Month Day Hour Minute Second TimeZone Format`。
- 构造：`datetime('2026-01-31')`、`datetime('now')`、`datetime('today')`、
  `datetime(serialNumber)`。
- 转换：`datenum`、`datevec`、`datestr`（可带 `'yyyy-mm-dd'`）、`timeofday`、
  `posixtime`、`exceltime`。
- 部件：`year/month/day/hour/minute/second/weekday/eomday`。
- 运算：`dateshift(t, 'start'|'end', 'day'|'month'|'year')`、
  `addtodate(t, q, 'day'|'month'|'year')`。
- 比较与相减：相减得到 duration（`Seconds` 字段）。

### 3.2 日历时长（caldays/calmonths/calyears）

```matlab
t = datetime('2026-01-31');
t1 = t + calmonths(1);     % 2026-02-28（月末夹取）
t2 = t + caldays(1);       % 2026-02-01
t3 = datetime('2024-02-29') + calyears(1);  % 2025-02-28
```

- `caldays(n)`/`calmonths(n)`/`calyears(n)` 返回日历时长 struct
  （`CalendarDuration`、`Months`、`Days`）。
- `datetime ± calendarDuration` 支持；月份运算后日期超月长时夹取月末。

### 3.3 duration

- `duration(h, m, s)` → 字段 `Seconds`。
- `hours/minutes/seconds/days` 转换辅助。

### 3.4 时区

- `TimeZone` 字段（默认 'UTC'）；`tzoffset` 提供偏移辅助。
- 1.x 不做时区数据库换算（按串保存/显示）。

## 4. 分类与时间表

- `categorical`：`categories`、`countcats`、`addcats`、`renamecats`、`removecats`、
  `reordercats`、`mergecats`、`iscategorical`。
- `c == 'a'` 逻辑比较；`addcats(c, {'c'})` 加类别。
- `timetable`：`Time`/`Data` struct；`ttsort`/`retime`/`synchronize`。

## 5. IO 函数表

| 类别 | 函数 |
|---|---|
| 文本 | `fileread`、`filewrite`、`fopen`、`fclose`、`fprintf`、`fscanf`、`fread` |
| 数据 | `readmatrix`、`writematrix`、`readtable`、`writetable`、`dlmread`、`xlsxread`/`xlsxwrite`、`readcell`、`sheetnames` |
| MAT | `load`、`save`、`adytum mat ls` |
| JSON | `jsonencode`、`jsondecode` |
| 目录 | `dir`、`mkdir`、`rmdir`、`delete`、`copyfile`、`movefile`、`isfile`、`isfolder` |
| 路径 | `fullfile`、`fileparts`、`filesep`、`pathsep`、`tempname`、`tempdir`、`pwd`、`cd` |
| 路径管理 | `addpath`、`rmpath`、`path`、`which` |

## 6. 常见错误

- `Adytum:InvalidDate`：日期字符串无法解析（用 YYYY-MM-DD）。
- `Adytum:FormatError`：文件容器损坏。
- `Adytum:MatFormat` / `Adytum:MatUnsupported`：MAT 文件不支持。
- `Adytum:Xlsx`：xlsx 打不开/非 zip。
- `Adytum:UnknownTableVariable`：访问不存在的列。

## 7. 与 MATLAB 的差异

- 日期存储为 struct（不是对象）；`datetime(2026,1,31)` 组件构造不支持。
- `duration` 为 `Seconds` struct。
- `timetable` 为最小集（struct）。
- 规划类优化（linprog/fmincon 等）未实现。
- `formats` 是文件级解析，不执行 `.mlx`/`.slx` 语义。

## 8. 练习

1. `t = datetime('2026-01-31') + calmonths(1); disp([t.Month t.Day])`
2. `d = duration(1, 30, 0); disp(d.Seconds)`
3. `c = categorical({'a','b','a'}); disp(countcats(c))`
4. `p = periodogram([1 2 3 4]); disp(numel(p))`
5. `S = stft(sin(2*pi*(0:63)/16), 16, 8); disp(size(S))`
6. `L = bwlabel([1 1 0; 1 0 0; 0 0 1]); disp(max(L(:)))`
7. `r = betainv(0.6875, 2, 3); disp(abs(r - 0.5) < 1e-6)`
8. `x = lsqcurvefit(@(a, x) a(1)*exp(-a(2)*x), [1 0.5], [0 1], [2 2*exp(-1)]); disp(x(1))`

## 9. 未实现的工具箱条目（文档化降级）

- 优化：`linprog`、`quadprog`、`intlinprog`、`fmincon`。
- 信号：`butter`、`cheby1`。
- 图像：`watershed`。
- 特殊：`logm`。
- 机器学习：`svmtrain`。
- 调用这些会得到 `Adytum:UndefinedFunction`；见 `docs/compat.md` 与
  `docs/coverage-matrix.md`。

## 附录 A：统计函数速查

| 用途 | 函数 |
|---|---|
| 中心趋势 | `mean median mode geomean harmmean trimmean` |
| 离散度 | `std var range iqr mad` |
| 分位 | `quantile prctile median` |
| 滑窗 | `movmean movsum movmedian movmax movmin movprod movvar movstd` |
| NaN 感知 | `nanmean nanmedian nanstd nanvar nanmax nanmin nansum` |
| 异常/缺失 | `isoutlier rmoutliers fillmissing rmmissing` |
| 相关性 | `corr corrcoef cov` |
| 标准化 | `zscore normalize rescale` |
| 随机 | `rand randn randperm randsample datasample normrnd exprnd gamrnd` |

## 附录 B：分布函数速查

| 分布 | CDF | PDF | 逆 |
|---|---|---|---|
| 正态 | `normcdf` | `normpdf` | `norminv` |
| t | `tcdf` | `tpdf` | `tinv` |
| F | `fcdf` | `fpdf` | `finv` |
| 卡方 | `chi2cdf` | `chi2pdf` | `chi2inv` |
| Beta | `betainc` | — | `betainv` |
| 指数 | `expcdf` | `exppdf` | `expinv` |
| 泊松 | `poisscdf` | `poisspdf` | `poissinv` |
| 几何 | `geocdf` | `geopdf` | `geoinv` |
| 均匀 | `unifcdf` | `unifpdf` | `unifinv` |
| 二项 | `binocdf` | `binopdf` | `binoinv` |

## 附录 C：信号与图像函数速查

- 信号：`hamming hann sawtooth square sinc fft ifft fft2 ifft2 fftn ifftn fftshift
  ifftshift filter filtfilt conv conv2 fir1 freqz periodogram pwelch stft
  spectrogram hilbert xcorr resample wavedec dct2 idct2`。
- 图像：`imcrop imresize imrotate rgb2gray histeq imadjust graythresh imnoise
  imfilter medfilt2 filter2 fspecial normxcorr2 bwlabel regionprops strel edge
  imread imwrite imshow`。

## 附录 D：日期函数速查

| 用途 | 函数 |
|---|---|
| 构造 | `datetime`、`datenum`、`datevec`、`datestr` |
| 部件 | `year month day hour minute second weekday eomday timeofday` |
| 偏移/编算 | `addtodate`、`dateshift`、`caldays`、`calmonths`、`calyears`、`duration` |
| 时间戳 | `posixtime`、`exceltime`、`tzoffset` |
| 其它 | `tic`、`toc`、`clock`、`now`、`date` |

## 附录 E：序列化例子

```matlab
% 时间 + 数值 → timetable 重采样
T = timetable([1 2 3], [10; 20; 30]);
R = retime(T, [1.4 2.6]);
disp(R.Data');

% 两张时间表按共同时间对齐
J = synchronize(T, timetable([1 2 4], [7; 8; 9]));
disp(J.Time);

% 日期运算
t = datetime('2026-01-31');
disp([(t + calmonths(1)).Month, (t + caldays(1)).Day]);

% 分类统计
c = categorical({'a', 'b', 'a'});
disp(countcats(c));
```

## 附录 F：formats 命令示例集

```sh
adytum mat ls corpus/files/sample.mat
adytum formats extract corpus/formats/mlx/sample.mlx -o /tmp/mlxout
adytum formats extract corpus/formats/fig/sample.fig -o /tmp/figout
adytum formats render corpus/formats/fig/sample.fig /tmp/fig.svg
adytum formats disasm corpus/formats/p/sample.p
```

- `extract` 前先用 `inspect` 确认格式。
- 损坏文件：`Adytum:FormatError: <fmt>: <reason>`。
- 每格式 ≥3 样本；验收用 `oracle run --suite formats`。

## 附录 G：本机验证命令

```sh
./target/release/adytum oracle run --suite builtins --json
./target/release/adytum oracle run --suite toolbox  --json
./target/release/adytum oracle run --suite toolbox2 --json
./target/release/adytum oracle run --suite formats  --json
```

- builtins/toolbox/toolbox2/formats 全过是验收口径。
- `toolbox2` 覆盖第二梯队（图像/信号/统计/特殊函数），共 100 例。
- `oracle record --suite toolbox2` 可重新录制黄金值。

## 附录 H：常见问题

- **`datetime('2026-01-31')` 解析失败？** 检查 `-` 分隔与日期合法性。
- **`datetime(2026,1,31)` 结果怪？** 只接受字符串或 serial 数值。
- **时区未生效？** 1.x 不做时区换算。
- **`timetable` 的 Time 是 datetime 吗？** 最小集用数值时间轴。
- **`lsqcurvefit` 发散？** 调整初值；检查函数平滑。
- **`fitgmdist` 收敛慢？** 迭代上限 100；初值取前 k 行。
- **`.p` 是什么？** 文件级元数据/常量表导出，不反编译第三方代码。

## 附录 I：IO 与日期注意事项

- 大文件用 `readmatrix`/`fread`，避免逐行 `fscanf` 循环。
- 日期字符串统一 `YYYY-MM-DD`（带时间 `YYYY-MM-DD HH:MM:SS`）。
- `calmonths` 对月末夹取（1-31 + 1 月 → 2-28）。
- `save`/`load` 时变量名随文件保存，`load` 回到工作区。
- `formats` 只读文件，`extract` 只写 `-o` 目标目录。

## 附录 J：工具箱与 IO 自检清单

1. `datetime('2026-01-31') + calmonths(1)` → 2 月 28 日（月末夹取）。
2. `duration(1, 30, 0).Seconds` → 5400。
3. `categorical({'a','b','a'})` → `countcats` 为 [2 1]。
4. `periodogram([1 2 3 4])` 长度 4。
5. `bwlabel([1 1 0; 1 0 0; 0 0 1])` → 2 个连通域。
6. `betainv(0.6875, 2, 3)` ≈ 0.5。
7. `xlsxwrite` / `xlsxread` 读写矩阵一致。
8. `formats inspect` 对损坏文件返回 `FormatError` 而非 panic。
