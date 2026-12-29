# 05 工具箱、IO 与日期

本章覆盖数学工具箱（统计/信号/图像/优化/特殊函数）、文件与格式 IO（`formats`）、
日期时间与日历、以及 `.mat/.mlx/.fig/.slx/.p` 的文件级处理。

## 1. 数学工具箱

### 1.1 统计

- 描述：`mean`、`median`、`mode`、`std`、`var`、`min`、`max`、`range`、`iqr`。
- 分位：`quantile`、`prctile`、`median`、`mad`、`trimmean`、`geomean`、`harmmean`。
- 滑窗：`movmean`、`movsum`、`movmedian`、`movmax`、`movmin`、`movprod`、`movvar`、`movstd`。
- 缺失：`nanmean`、`nanmedian`、`nanstd`、`nanvar`、`nanmax`、`nanmin`、`nansum`。
- 异常值：`isoutlier`、`rmoutliers`；`fillmissing`、`rmmissing`。
- 相关/协方差：`corr`、`corrcoef`、`cov`；标准化 `zscore`、`normalize`、`rescale`。
- 随机：`rand`、`randn`、`randperm`、`randsample`、`datasample`、`normrnd`、`exprnd`、`gamrnd`。
- 分布 CDF/PDF/逆：`normcdf/normpdf/norminv`、`tcdf/tpdf/tinv`、`fcdf/fpdf/finv`、
  `chi2cdf/chi2pdf/chi2inv`、`betainc/betainv`、`gammainc`、`expcdf/exppdf/expinv`、
  `poisscdf/poisspdf/poissinv`、`geocdf/geopdf/geoinv`、`unifcdf/unifpdf/unifinv`、`binocdf/binopdf/binoinv`。
- 检验：`ttest`、`ttest2`、`anova1`、`anova2`。
- 学习/建模：`pca`、`fitlm`、`kmeans`、`knnsearch`、`fitgmdist`、`lsqcurvefit`、`lsqnonlin`。

### 1.2 信号

- 窗：`hamming`、`hann`、`sawtooth`、`square`、`sinc`。
- 滤波：`filter`、`filtfilt`、`conv`、`conv2`、`fir1`、`freqz`。
- FFT：`fft`、`ifft`、`fft2`、`ifft2`、`fftn`、`ifftn`、`fftshift`、`ifftshift`。
- 频谱：`periodogram`、`pwelch`、`stft`、`spectrogram`。
- 其它：`hilbert`、`xcorr`、`resample`、`wavedec`（Haar）。
- `dct2`/`idct2` 为 DCT-II 变换。

### 1.3 图像

- 几何：`imcrop`、`imresize`、`imrotate`。
- 灰度/颜色：`rgb2gray`。
- 增强：`histeq`、`imadjust`、`graythresh`、`imnoise`。
- 滤波：`imfilter`、`medfilt2`、`filter2`、`fspecial`、`normxcorr2`。
- 二值/形态：`bwlabel`、`regionprops`、`strel`、`edge`。
- IO：`imread`、`imwrite`、`imshow`（P2/PGM 等简单格式）。

### 1.4 优化

- `fzero(f, x0)`：一元方程求根。
- `fminsearch(f, x0)`：Neder-Mead 单纯形极小化。
- `fminbnd(f, a, b)`：一维有界极小化。
- `integral(f, a, b)`：数值积分（自适应）。
- `lsqcurvefit`、`lsqnonlin`：Gauss-Newton 非线性最小二乘。
- `linprog`/`quadprog`/`intlinprog`/`fmincon` 等未实现（见 §9）。

### 1.5 特殊函数

- `gamma`、`gammaln`、`gammainc`、`beta`、`betainc`、`betainv`、`erf`、`erfc`。
- `besselj(n, x)`（整数阶幂级数）、`legendre(n, x)`。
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
| `.mlapp`/`.app` | ✓（识别/提取） | ✓（若含 XML） | — |
| `.mat` | ✓（`adytum mat ls`） | — | `load`/`save` |

- 损坏/截断文件返回 `Adytum:FormatError: <fmt>: <reason>`，不 panic。
- `corpus/formats/` 下 15+ 自建样本，`oracle run --suite formats` 15/15。

## 3. 日期与时间

### 3.1 datetime

```matlab
t = datetime('2026-03-15 10:20:30');
disp([t.Year, t.Month, t.Day, t.Hour, t.Minute, t.Second]);
```

- 字段：`Year Month Day Hour Minute Second TimeZone Format`。
- 构造：`datetime('2026-01-31')`、`datetime('now')`、`datetime('today')`、
  `datetime(serialNumber)`（数值 serial）。
- 转换：`datenum(t)`、`datevec(t)`、`datestr(t)`、`datestr(t, 'yyyy-mm-dd')`、
  `timeofday`、`posixtime`、`exceltime`。
- 部件：`year/month/day/hour/minute/second/weekday/eomday`。
- 运算：`dateshift(t, 'start'|'end', 'day'|'month'|'year')`、`addtodate(t, q, 'day'|'month'|'year'|...)`。
- 比较：`< <= > >= == ~=`；相减得到 duration（`Seconds` 字段）。

### 3.2 日历时长（caldays/calmonths/calyears）

```matlab
t = datetime('2026-01-31');
t1 = t + calmonths(1);     % 2026-02-28（月末夹取）
t2 = t + caldays(1);       % 2026-02-01
t3 = datetime('2024-02-29') + calyears(1);  % 2025-02-28
```

- `caldays(n)`/`calmonths(n)`/`calyears(n)` 返回日历时长 struct（`CalendarDuration`、`Months`、`Days`）。
- `datetime ± calendarDuration` 支持；月份运算后若日超月长则夹取月末。

### 3.3 duration

- `duration(h, m, s)` → 字段 `Seconds`（数值）。
- `hours/minutes/seconds/days` 转换辅助。

### 3.4 时区

- `TimeZone` 字段（默认 'UTC'）；`tzoffset` 提供偏移辅助。
- 1.x 不做时区数据库换算（按串保存/显示）。

## 4. 分类与时间表

- `categorical`：`categories`、`countcats`、`addcats`、`renamecats`、`removecats`、
  `reordercats`、`mergecats`、`iscategorical`。
- `c == 'a'` 逻辑比较；`c2 = addcats(c, {'c'})`。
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

- `Adytum:InvalidDate`：日期字符串格式无法解析（用 YYYY-MM-DD）。
- `Adytum:FormatError`：文件容器损坏。
- `Adytum:MatFormat` / `Adytum:MatUnsupported`：MAT 文件不支持。
- `Adytum:Xlsx`：xlsx 打不开/非 zip。
- `Adytum:UnknownTableVariable`：访问不存在的列。

## 7. 与 MATLAB 的差异

- 日期存储为 struct（不是 MATLAB 的 datetime 对象）；`datetime(2026,1,31)`
  的组件式构造不支持（用字符串或 serial）。
- `duration` 为 `Seconds` struct。
- `timetable` 为最小集（struct）。
- 优化/线代规划类（linprog/fmincon/…）未实现（保持简化）。
- `formats` 是 file-level 解析，不执行 `.mlx`/`.slx` 语义。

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
- 信号：`butter`、`cheby1`、`freqz` 之外的大量滤波设计。
- 图像：`watershed` 等高级分割。
- 特殊：`logm`（矩阵对数）、`svmtrain`。
- 说明：遇到这些函数会报 `UndefinedFunction`；可用 `docs/compat.md` 查替代方案。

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

| 分布 | CDF | PDF | 逆 | 其它 |
|---|---|---|---|---|
| 正态 | `normcdf` | `normpdf` | `norminv` | `normrnd` |
| t | `tcdf` | `tpdf` | `tinv` | `ttest` `ttest2` |
| F | `fcdf` | `fpdf` | `finv` | `anova1` `anova2` |
| 卡方 | `chi2cdf` | `chi2pdf` | `chi2inv` | `gammainc` |
| Beta | `betainc` | — | `betainv` | `beta` |
| 指数 | `expcdf` | `exppdf` | `expinv` | `exprnd` |
| 泊松 | `poisscdf` | `poisspdf` | `poissinv` | `gamrnd` |
| 几何 | `geocdf` | `geopdf` | `geoinv` | — |
| 均匀 | `unifcdf` | `unifpdf` | `unifinv` | — |
| 二项 | `binocdf` | `binopdf` | `binoinv` | — |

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
| 构造 | `datetime`（字符串/serial）、`datenum`、`datevec`、`datestr` |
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
disp([ (t + calmonths(1)).Month, (t + caldays(1)).Day ]);

% 分类统计
c = categorical({'a', 'b', 'a'});
disp(countcats(c));
```

## 附录 F：formats 命令示例集

```sh
# 查看 .mat 布局
adytum mat ls corpus/files/sample.mat

# mlx 提取（代码/输出/图片）
adytum formats extract corpus/formats/mlx/sample.mlx -o /tmp/mlxout

# fig 提取对象树 + 渲染
adytum formats extract corpus/formats/fig/sample.fig -o /tmp/figout
adytum formats render corpus/formats/fig/sample.fig /tmp/fig.svg

# p 代码反汇编
adytum formats disasm corpus/formats/p/sample.p
```

- `extract` 输出 JSON 或文本前先 `inspect` 确认格式。
- 损坏文件：`Adytum:FormatError: <fmt>: <reason>`。
- `corpus/formats/` 每格式 ≥3 样本；`oracle run --suite formats` 为验收。

## 附录 G：工具箱未实现清单（降级记录）

- 优化规划：`linprog`、`quadprog`、`intlinprog`、`fmincon`。
- 信号设计：`butter`、`cheby1`。
- 图像高级：`watershed`。
- 特殊函数：`logm`。
- 机器学习：`svmtrain`。
- 这些名称调用会得到 `Adytum:UndefinedFunction`；
  `docs/compat.md` 记录差异；`docs/coverage-matrix.md` 标记为「无」。

## 附录 H：常见问题

- **`datetime('2026-01-31')` 解析失败？** 检查 `-` 分隔与日期合法性；或用 `datetime('2026/01/31')` 视实现。
- **`datetime(2026,1,31)` 结果怪？** 略：本实现 `datetime` 只接受字符串
  或 serial 数值，不解析组件参数（见 §7）。
- **时区未生效？** 1.x 不做时区换算，`TimeZone` 仅记录。
- **`timetable` 的 Time 是 datetime 吗？** 最小集用数值/向量时间轴。
- **`lsqcurvefit` 发散？** 初值 + 缩放；或检查函数是否平滑。
- **`fitgmdist` 收敛慢？** 迭代上限 100；初值取前 k 行。
- **读取 `.p` 是什么？** 文件级元数据/常量表导出，不反编译第三方代码。

## 附录 I：本机验证命令（工具箱）

```sh
./target/release/adytum oracle run --suite builtins --json
./target/release/adytum oracle run --suite toolbox  --json
./target/release/adytum oracle run --suite toolbox2 --json
./target/release/adytum oracle run --suite formats  --json
```

- builtins/toolbox/toolbox2/formats 均全过是工具箱与 IO 的验收口径。
- `toolbox2` 覆盖第二梯队（图像/信号/统计/特殊函数），共 100 例。
- `oracle record --suite toolbox2` 可重新录制黄金值。

## 附录 J：IO 与日期注意事项

- 读入大文件时用 `readmatrix`/`fread`（而不是逐行 `fscanf` 循环）。
- 日期字符串建议统一 `YYYY-MM-DD`（带时间用 `YYYY-MM-DD HH:MM:SS`）。
- `calmonths` 对月末做夹取（1-31 + 1 月 → 2-28）。
- 保存/加载 `.mat` 时变量名随文件保存，`load` 回到工作区。
- `formats` 子命令只读文件，不改动原文件（`extract` 只写 `-o` 目标目录）。
