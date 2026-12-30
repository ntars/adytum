# 04 数据与表格

本章覆盖文件读写、CSV/TSV、Excel、MAT、JSON、表格（table）、时间表（timetable）、
结构体/单元格与数据整理。

## 1. 数据模型

- 数值矩阵（`double` 列主序）是基础；表格（`table`）带列名，每列同长度。
- `table`：`T = table([1;2], [3;4], 'VariableNames', {'A', 'B'})`；`height(T)`/`width(T)`；`T.A`。
- `cell`：异构容器；`c{k}` 取内容，`c(k)` 取子 cell。
- `struct`：字段名；`s.a`、`s.(name)`、`struct array`。
- 空值与 NaN：数值用 `NaN`；cell 用 `{[]}`；表格里的缺失可用 `rmmissing`。

## 2. 文件读写速览

| 函数 | 用途 |
|---|---|
| `readmatrix(file)` | 读数值矩阵（CSV/TSV/XLSX 数值） |
| `writematrix(M, file)` | 写数值矩阵（CSV/XLSX） |
| `readtable(file)` | 读表（表头 + 列） |
| `writetable(T, file)` | 写表 |
| `readcell(file)` | 读为 cell 数组（xlsxread 数值） |
| `xlsxread(file)` | 读 .xlsx 首个工作表数值矩阵 |
| `xlsxwrite(file, M)` | 写 .xlsx 数值矩阵 |
| `sheetnames(file)` | 工作表名（读 `xl/workbook.xml`） |
| `dlmread(file, delim)` | 分隔文本 → 矩阵 |
| `fileread(f)` / `filewrite(f, s)` | 文本读写 |
| `jsonencode(v)` / `jsondecode(s)` | JSON 互转 |
| `load(f)` / `save(f, ...)` | `.mat` v5/v6/v7（v7.3 只读） |

## 3. CSV / TSV

```matlab
M = readmatrix('data.csv');
disp(size(M));
writematrix(M, 'out.csv');
T = readtable('data.csv');
disp(height(T));
writetable(T, 'out.csv');
```

- 分隔符自动检测（`,` 或 tab）；可选表头行。
- 非数值列在数值矩阵中变为 `NaN`。
- `readtable` 列名来自表头；无表头时列名为变量名。
- 作为更底层的替代：`dlmread(file, ',')` 直接按分隔符解析。

## 4. Excel（.xlsx）

```matlab
xlsxwrite('m.xlsx', [1 2; 3 4]);
M = xlsxread('m.xlsx');          % 2x2
C = readcell('m.xlsx');          % cell 2x2（数值为 cell 内容）
s = sheetnames('m.xlsx');        % {'Sheet1'}
```

- 仅支持 `.xlsx`（自研 zip+SpreadsheetML）；`.xls`（旧二进制）会被明确拒绝。
- 单表写入/读取（首个工作表）；`sheetnames` 读 workbook.xml 名称。
- 数值以 double 读写；空单元格在数值矩阵中为 `NaN`。

## 5. MAT 文件

```matlab
A = magic(4); b = 'text';
save('f.mat', 'A', 'b');
S = load('f.mat');
disp(S.A);
```

- 支持 v5/v6/v7（zip/miCOMPRESSED）与 v7.3（HDF5-pure 读取）。
- v7.3 写入不支持（只读）；保存用 v6/v7。
- 变量名/维度/类型（double/char/sparse/struct/cell）保留。
- `load(file)` 在本实现中总是把变量赋到工作区（差异见 `docs/compat.md`）。

## 6. JSON

```matlab
j = jsonencode([1 2 3]);        % '[1,2,3]'
v = jsondecode(j);               % [1 2 3]
o = jsondecode('{"a": 1, "b": [2, 3]}');
disp(o.a);
```

- 对象 ↔ struct；数组 ↔ 数值数组/cell；字符串 ↔ char。
- `jsonencode` 用于标量/数组/struct（不支持复杂对象）。

## 7. 表格（table）

- 构造：`T = table(v1, v2, 'VariableNames', {'A', 'B'})` 或 `table(v1, v2, 'VariableNames', {'A', 'B'})`。
- 信息：`height(T)` 行数、`width(T)` 列数、`size(T)`、`T.Properties`。
- 列访问：`T.A`（列向量）；拆列/并列：`table2array` / `array2table`。
- 行访问：`T(1, :)`、`T{i, j}`（cell 式）等（视实现）。
- 转换：`table2struct` / `struct2table` / `table2cell` / `cell2table`。
- 分组：`groupsummary(T, 'G', @mean)`；`rowfun(@f, T)`。
- 连接：`innerjoin(TA, TB)`、`outerjoin(TA, TB)`（按共享键列）。
- 排序：`sortrows(T, 'A')`；`rmmissing(T)`。

```matlab
T = table([1; 2; 3], [10; 20; 30], 'VariableNames', {'A', 'B'});
S = table2struct(T);           % struct array
C = table2cell(T);             % cell
T2 = struct2table(S);          % 回 table
```

## 8. 时间表（timetable，最小集）

```matlab
T = timetable([1 2 3], [10; 20; 30]);
T = ttsort(T);                 % 按时间排序
R = retime(T, [1.4 2.6]);      % 最近邻重采样
J = synchronize(T, timetable([2 3 4], [7; 8; 9]));
```

- `timetable(t, v)`：`struct`（字段 `Time` 与 `Data`）。
- `ttsort`：按 Time 排序；`retime(tq)`：最近邻重采样。
- `synchronize(A, B)`：按共同时间对齐 → `Time`/`DataA`/`DataB`。

## 9. 结构体与 cell 数据操作

- 结构体：`s.a`、`s.(name)`、`isfield`、`fieldnames`、`rmfield`、`setfield`、`getfield`。
- 结构数组：`s(1).x`、`[s.x]`（逗号列表展开需支持时）。
- cell：`num2cell`、`cell2mat`、`cellfun`、`cell2struct`/`struct2cell`。
- 遍历表格列：`for k = 1:width(T), v = T.(names{k}); end`。

## 10. 数据整理常见操作

- 去 NaN/缺失：`rmmissing`、`ismissing`、`isnan`、`isnan` 掩码。
- 缺失填充：`fillmissing(v)`（线性插值；端点取最近值）。
- 异常值：`isoutlier(v)`、`rmoutliers(v)`（3 倍 MAD）。
- 统计：`mean`、`median`、`std`、`var`、`quantile`、`prctile`、`iqr`。
- 归一化：`normalize`、`rescale`。
- 排序/去重：`sort`、`sortrows`、`unique`。
- 重塑/合并：`reshape`、`repmat`、`cat`、`horzcat`、`vertcat`。
- 分组聚合：`accumarray`、`groupsummary`、`rowfun`。

## 11. 文件与目录

- `filesep` / `pathsep` / `fullfile` / `fileparts`。
- `dir`、`mkdir`、`rmdir`、`delete`、`copyfile`、`movefile`。
- `isfile`、`isfolder`、`isabsolute`、`tempname`、`tempdir`。
- `fopen`/`fclose`/`fread`/`fwrite`/`fprintf`/`fscanf` 低层文件 I/O。

## 12. 常见错误与排错

- `Adytum:Xlsx`：文件不是合法 zip 或不存在。
- `Adytum:FormatError`：文件格式不支持或损坏。
- `InvalidJSON`：JSON 文本非法。
- 表格维度：`TableDimensionMismatch`（列长度不一致）。
- `UnknownTableVariable`：列名拼写错。
- `.xls` 旧格式：显式不支持——请转 `.xlsx`。

## 13. 与 MATLAB 的差异

- `load(file)` 总是赋值到工作区（不返回结构体），已在 `docs/compat.md` 记录。
- `.xls` / v7.3 写入不支持。
- `readtable`/`readmatrix` 为自研最小实现：非数值列读成 NaN。
- `timetable` 为最小集（时间列 + 数值数据）。
- `jsonencode`/`jsondecode` 基于 serde_json；不支持自定义类对象。
- 没有 `datastore`/`tall`（大数据集迭代器）。

## 14. 小练习（可运行）

1. `f = [tempname() '.csv']; writematrix([1 2; 3 4], f); disp(readmatrix(f));`
2. `f = [tempname() '.xlsx']; xlsxwrite(f, [1 2; 3 4]); disp(sheetnames(f));`
3. `T = table([1;2], [3;4], 'VariableNames', {'A', 'B'}); disp(height(T) + width(T));`
4. `S = table2struct(table([1;2], 'VariableNames', {'A'})); disp(S(2).A);`
5. `C = table2cell(table([1;2], 'VariableNames', {'A'})); disp(C{2, 1});`
6. `j = jsonencode([1 2 3]); disp(jsondecode(j));`
7. `d = dlmread(f, ','); disp(d(2, 2));`
8. `T = timetable([2 1], [20; 10]); T = ttsort(T); disp(T.Time);`
9. `T = timetable([1 2 3], [10;20;30]); R = retime(T, [1.4 2.6]); disp(R.Data');`
10. `v = fillmissing([1 NaN 3]); disp(v);`

## 附录 A：数据函数分类表

| 类别 | 函数 |
|---|---|
| CSV/TSV | `readmatrix writematrix readtable writetable dlmread` |
| Excel | `xlsxread xlsxwrite readcell sheetnames` |
| MAT | `load save` |
| JSON | `jsonencode jsondecode` |
| 表 | `table height width table2array array2table table2struct struct2table table2cell cell2table groupsummary rowfun innerjoin outerjoin sortrows rmmissing` |
| 时间表 | `timetable ttsort retime synchronize` |
| 结构/cell | `struct struct2cell cell2struct fieldnames isfield rmfield setfield getfield num2cell cell2mat cellfun` |
| 目录/文件 | `dir mkdir rmdir delete copyfile movefile isfile isfolder fullfile fileparts fileread filewrite fopen fclose` |

## 附录 B：文件格式对照

| 扩展名 | 读 | 写 | 备注 |
|---|---|---|---|
| `.csv` / `.tsv` | ✓ | ✓ | readmatrix / writematrix |
| `.xlsx` | ✓ | ✓ | 单表、数值 |
| `.xls` | ✗ | ✗ | 旧二进制格式不支持 |
| `.mat` v5/v6/v7 | ✓ | ✓ | 自研 |
| `.mat` v7.3 | ✓ | ✗ | HDF5-pure 只读 |
| `.json` | ✓ | ✓ | jsonencode/jsondecode |
| `.mlx` / `.fig` / `.slx` / `.p` | 文件级 | ✗ | `adytum formats ...` |

## 附录 C：常见数据整理配方

```matlab
% 去 NaN 后统计
v = [1 NaN 3 5];
disp(mean(v(~isnan(v))));

% 缺失填充
disp(fillmissing([1 NaN 3]));

% 异常值检测
tf = isoutlier([1 2 3 100]);   % 100 被判为异常
disp(rmoutliers([1 2 3 100]));

% 归一化
disp(rescale([1 2 3 4], 0, 1));
```

## 附录 D：常见问题

- **readmatrix 读出 NaN？** 有非数值单元格/表头；
- **xlsx 只读第一张表？** 是（最小集）。
- **save 的 .mat 里怎样存字符串？** `char`/`cell` 均可存 v7。
- **为什么 load 要 return 结构？** 本实现直接赋值（`load(f)` 后变量在工作区）。
- **表格列名冲突？** 表头重复时列名可能重命名；
- **时间和日期列？** 用 `datetime` 字符串/`datenum` 数值，或 `timetable`。

## 附录 E：表格 API 示例集

```matlab
% 构造与访问
T = table([1; 2; 3], [4; 5; 6], 'VariableNames', {'A', 'B'});
h = height(T); w = width(T);
colA = T.A;               % 列向量
n = numel(colA);

% 转换
S = table2struct(T);       % struct array（每行一个）
C = table2cell(T);         % cell
M = table2array(T);        % 数值矩阵
T2 = array2table(M);       % 回 table（列名 Var1..）
T3 = cell2table(C);
T4 = struct2table(S);
```

- `table2array` 要求所有列可拼接为数值；否则用 `table2cell`。
- `struct2table` 需要同字段的 struct 数组；`table2struct` 产出 struct 数组。
- 分组：`groupsummary(T, 'A', @mean)` 返回按 A 分组的统计表。
- `rowfun(@(x) x * 2, T)`（按行应用单参函数）。
- 连接：`innerjoin(TA, TB)` 只保留共有键；`outerjoin` 保留全部（缺值 NaN/空）。

## 附录 F：文件 I/O 低层示例

```matlab
fid = fopen('/tmp/t.txt', 'w');
fprintf(fid, 'x=%d\n', 42);
fclose(fid);
s = fileread('/tmp/t.txt');
disp(strtrim(s));

fid = fopen('/tmp/b.csv', 'r');
A = fread(fid, 100, 'uint8');
fclose(fid);
disp(numel(A));
```

- `fopen` 模式：'r' 读、'w' 写、'a' 追加、'rb'/'wb' 二进制。
- `fread` 读取原始字节（配合 `uint8` 等）；`fprintf` 格式化写入。
- `fileread` 简化：整文件读成 char；`filewrite(path, str)` 整文件写。
- 用 `tempname()` 生成临时文件名，`tempdir()` 取临时目录。

## 附录 G：CSV 读写细节

- `readmatrix(f)`：自动按逗号/空白分隔；每行等宽；缺失值 → NaN。
- `writematrix(M, f)`：默认逗号分隔；保留浮点数值。
- `readtable(f)`：第一条非数值行作为表头；列类型（数值→double）。
- `writetable(T, f)`：先写表头行再写各列数据。
- 空文件：`readmatrix` 返回 `[]`（0×0）。
- 日期/字符串列：在数值矩阵里无法表示 → 用 `readtable`/`readcell`。

## 附录 H：MAT 文件说明

- 保存示例：`save('x.mat', 'A', 'B')`（变量名作为字符串参数）。
- 读取：`load('x.mat')` → 变量回工作区；`S = load('x.mat')` 在 MATLAB
  返回结构，本实现通常直接赋值。
- 支持类型：double / sparse / char / cell / struct / logical。
- 压缩：`-v7` 的 miCOMPRESSED；读取 v5/v6/v7 均可。
- v7.3：HDF5 容器，可读不可写。
- 与 MATLAB 互通：`load`/`save` 由 `adytum-mat` 纯 Rust 实现。
- 备注：`corpus/files/` 只放自建样本，不含第三方数据。

## 附录 I：常见任务脚本片段

```matlab
% 1) CSV 列均值
M = readmatrix('data.csv');
disp(mean(M, 1));               % 每列均值（行向量）

% 2) 写回筛选后的结果
keep = M(:, 1) > 0;
writematrix(M(keep, :), 'out.csv');

% 3) 表格转 struct
T = table([1; 2], [3; 4], 'VariableNames', {'A', 'B'});
S = table2struct(T);
disp(S(1).B);

% 4) JSON 往返
j = jsonencode(struct('a', 1, 'b', 2));
o = jsondecode(j);
disp(o.a + o.b);

% 5) Excel 单表 + 表名
f = [tempname() '.xlsx'];
xlsxwrite(f, [1 2 3]);
s = sheetnames(f);
disp(s{1});
```

## 附录 J：数据清洗清单

1. 读入后先 `size` 确认维度。
2. 用 `any(isnan(v))` 检查缺失。
3. `fillmissing` 或 `rmmissing` 处理缺失。
4. `isoutlier`/`rmoutliers` 处理异常值。
5. `sortrows`/`unique` 整理顺序与去重。
6. 聚合用 `groupsummary`/`accumarray`。
7. 导出前 `writematrix`/`writetable` 检查分隔符与路径。

## 附录 K：教学练习

1. 用 `writematrix` 写一个 3×3 矩阵到临时 CSV，再 `readmatrix` 读回并验证相等。
2. 创建两列表格（A、B），`table2struct` 后取第 2 行的 B 值。
3. 用 `jsonencode`/`jsondecode` 往返一个含数组的 struct。
4. 对一个含 NaN 的向量做 `fillmissing` 与 `mean(v(~isnan(v)))`。
5. 用 `xlsxwrite`/`xlsxread` 写读一个矩阵并打印 `sheetnames`。
6. 用 `dlmread` 读取一个自建的 `,` 分隔文件（临时）。
7. 用 `timetable` + `retime` 做最近邻重采样并打印 `Data`。
8. 用 `isoutlier` 检出 `[1 2 3 100]` 中的异常点并用 `rmoutliers` 移除。
9. 用 `innerjoin` 合并两张带公共键的表并检查行数。
10. 用 `fopen`/`fprintf`/`fclose`/`fileread` 完成一次文本写读。
