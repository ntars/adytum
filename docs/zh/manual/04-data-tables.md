# 04 数据与表格（中文）

本章覆盖文件读写、CSV/TSV、Excel、MAT、JSON、表格（table）、时间表（timetable）、
结构体/单元格与数据整理。

## 1. 数据模型

- 数值矩阵（`double` 列主序）是基础；表格（`table`）带列名。
- `table`：`T = table([1;2], [3;4], 'VariableNames', {'A', 'B'})`；`height(T)`/`width(T)`；`T.A`。
- `cell`：异构容器；`c{k}` 取内容，`c(k)` 取子 cell。
- `struct`：字段名；`s.a`、`s.(name)`、`struct array`。
- 空值与 NaN：数值用 `NaN`；缺失可用 `rmmissing`/`fillmissing`。

## 2. 文件读写速览

| 函数 | 用途 |
|---|---|
| `readmatrix(file)` | 读数值矩阵（CSV/TSV/XLSX） |
| `writematrix(M, file)` | 写数值矩阵 |
| `readtable(file)` | 读表（表头 + 列） |
| `writetable(T, file)` | 写表 |
| `readcell(file)` | 读为 cell 数组（xlsxread 数值） |
| `xlsxread(file)` | 读 .xlsx 首个工作表数值矩阵 |
| `xlsxwrite(file, M)` | 写 .xlsx 数值矩阵 |
| `sheetnames(file)` | 工作表名（读 xl/workbook.xml） |
| `dlmread(file, delim)` | 分隔文本 → 矩阵 |
| `fileread(f)` / `filewrite(f, s)` | 文本读写 |
| `jsonencode(v)` / `jsondecode(s)` | JSON 互转 |
| `load(f)` / `save(f, ...)` | .mat v5/v6/v7（v7.3 只读） |

## 3. CSV / TSV

```matlab
M = readmatrix('data.csv');
disp(size(M));
writematrix(M, 'out.csv');
T = readtable('data.csv');
disp(height(T));
writetable(T, 'out.csv');
```

- 分隔符自动检测（`,` 或 tab）；可选表头。
- 非数值列在数值矩阵中变为 `NaN`。
- `readtable` 列名来自表头。
- 底层替代：`dlmread(file, ',')`。

## 4. Excel（.xlsx）

```matlab
xlsxwrite('m.xlsx', [1 2; 3 4]);
M = xlsxread('m.xlsx');          % 2x2
C = readcell('m.xlsx');          % cell
s = sheetnames('m.xlsx');        % {'Sheet1'}
```

- 仅支持 `.xlsx`（自研 zip+SpreadsheetML）；`.xls` 旧格式不支持。
- 单表写入/读取（首个工作表）；`sheetnames` 读 workbook 名称。
- 数值以 double 读写；空单元在数值矩阵里为 `NaN`。

## 5. MAT 文件

```matlab
A = magic(4); b = 'text';
save('f.mat', 'A', 'b');
S = load('f.mat');
disp(S.A);
```

- 支持 v5/v6/v7（zip/miCOMPRESSED）与 v7.3（HDF5-pure 读取）。
- v7.3 只读；保存用 v6/v7。
- 变量名/维度/类型（double/char/sparse/struct/cell）保留。
- 本实现 `load(file)` 总是把变量赋到工作区（差异见 `docs/compat.md`）。

## 6. JSON

```matlab
j = jsonencode([1 2 3]);        % '[1,2,3]'
v = jsondecode(j);               % [1 2 3]
o = jsondecode('{"a": 1, "b": [2, 3]}');
disp(o.a);
```

- 对象 ↔ struct；数组 ↔ 数值数组/cell；字符串 ↔ char。
- 不支持自定义类对象的编码。

## 7. 表格（table）

- 构造：`table(v1, v2, 'VariableNames', {'A', 'B'})` 或 `table(v1, v2, 'VariableNames', {'A','B'})`。
- 信息：`height`、`width`、`size`。
- 列访问：`T.A`；拆列：`table2array` / `array2table`。
- 转换：`table2struct` / `struct2table` / `table2cell` / `cell2table`。
- 分组：`groupsummary(T, 'G', @mean)`；`rowfun(@f, T)`。
- 连接：`innerjoin(TA, TB)`、`outerjoin(TA, TB)`。
- 排序：`sortrows(T, 'A')`；`rmmissing(T)`。

```matlab
T = table([1; 2; 3], [10; 20; 30], 'VariableNames', {'A', 'B'});
S = table2struct(T);
C = table2cell(T);
T2 = struct2table(S);
```

## 8. 时间表（timetable，最小集）

```matlab
T = timetable([1 2 3], [10; 20; 30]);
T = ttsort(T);
R = retime(T, [1.4 2.6]);
J = synchronize(T, timetable([2 3 4], [7; 8; 9]));
```

- `timetable(t, v)`：struct（`Time`/`Data`）。
- `ttsort`：按 Time 排序；`retime`：最近邻重采样。
- `synchronize(A, B)`：共同时间对齐 → `Time`/`DataA`/`DataB`。

## 9. 结构体与 cell 数据操作

- 结构体：`s.a`、`s.(name)`、`isfield`、`fieldnames`、`rmfield`、`setfield`、`getfield`。
- 结构数组：`s(1).x`。
- cell：`num2cell`、`cell2mat`、`cellfun`、`cell2struct`、`struct2cell`。
- 遍历表格列：`for k = 1:width(T), v = T.(names{k}); end`。

## 10. 数据整理常见操作

- 去 NaN/缺失：`rmmissing`、`ismissing`、`isnan`。
- 缺失填充：`fillmissing(v)`。
- 异常值：`isoutlier(v)`、`rmoutliers(v)`。
- 统计：`mean`、`median`、`std`、`var`、`quantile`、`prctile`、`iqr`。
- 归一化：`normalize`、`rescale`。
- 排序/去重：`sort`、`sortrows`、`unique`。
- 重塑/合并：`reshape`、`repmat`、`cat`、`horzcat`、`vertcat`。
- 分组聚合：`accumarray`、`groupsummary`、`rowfun`。

## 11. 文件与目录

- `filesep`/`pathsep`/`fullfile`/`fileparts`。
- `dir`、`mkdir`、`rmdir`、`delete`、`copyfile`、`movefile`。
- `isfile`、`isfolder`、`isabsolute`、`tempname`、`tempdir`。
- `fopen`/`fclose`/`fread`/`fwrite`/`fprintf`/`fscanf`。

## 12. 常见错误与排错

- `Adytum:Xlsx`：不是合法 zip 或文件不存在。
- `Adytum:FormatError`：格式不支持或损坏。
- `InvalidJSON`：JSON 文本非法。
- `TableDimensionMismatch`：表格列长度不一致。
- `UnknownTableVariable`：列名拼写错。
- `.xls`：显式不支持——转 `.xlsx`。

## 13. 与 MATLAB 的差异

- `load(file)` 总是赋值到工作区（不返回结构体）。
- `.xls` / v7.3 写入不支持。
- `readtable`/`readmatrix` 为自研最小实现（非数值列 → NaN）。
- `timetable` 为最小集。
- 无 `datastore`/`tall`。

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
| `.csv` / `.tsv` | ✓ | ✓ | readmatrix/writematrix |
| `.xlsx` | ✓ | ✓ | 单表、数值 |
| `.xls` | ✗ | ✗ | 旧格式不支持 |
| `.mat` v5/v6/v7 | ✓ | ✓ | 自研 |
| `.mat` v7.3 | ✓ | ✗ | 只读 |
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
tf = isoutlier([1 2 3 100]);
disp(rmoutliers([1 2 3 100]));

% 归一化
disp(rescale([1 2 3 4], 0, 1));
```

## 附录 D：常见问题

- **readmatrix 读出 NaN？** 存在非数值单元格/表头。
- **xlsx 只读第一张表？** 是（最小集）。
- **save 的 .mat 能存字符串吗？** `char`/`cell` 均可存 v7。
- **load 为什么要返回结构？** 本实现直接赋值到工作区。
- **表格列名冲突？** 重复表头可能被重命名。
- **时间/日期列？** 用 `datetime` 字符串或数值，或 `timetable`。

## 附录 E：低层文件 I/O 示例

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

- `fopen` 模式：`r`/`w`/`a`/`rb`/`wb`；
- `fread` 读原始字节；`fprintf` 格式化写；
- `fileread` 整文件读为 char；`filewrite` 整文件写；
- `tempname()` 生成临时文件名，`tempdir()` 取临时目录。

## 附录 F：表格 API 示例集

```matlab
T = table([1; 2; 3], [4; 5; 6], 'VariableNames', {'A', 'B'});
h = height(T); w = width(T);
colA = T.A;

S = table2struct(T);
C = table2cell(T);
M = table2array(T);
T2 = array2table(M);
T3 = cell2table(C);
T4 = struct2table(S);
```

- `table2array` 要求所有列可转为数值；
- `struct2table` 需要同字段的 struct 数组；
- `groupsummary` 返回按组分组的统计；
- `rowfun(@(r) r, T)` 按行应用函数。

## 附录 G：数据清洗清单

1. 读入后 `size` 确认维度。
2. `any(isnan(v))` 检查缺失。
3. `fillmissing` 或 `rmmissing`。
4. `isoutlier`/`rmoutliers`。
5. `sortrows`/`unique` 整理。
6. `groupsummary`/`accumarray` 聚合。
7. `writematrix`/`writetable` 导出并检查路径。

## 附录 H：更多教学练习

1. `writematrix` 写 3×3 矩阵到临时 CSV，再读回并比较相等。
2. 两列表格 `table2struct` 后取第 2 行 B 值。
3. `jsonencode`/`jsondecode` 往返含数组的 struct。
4. 对含 NaN 向量 `fillmissing` 并 `mean(v(~isnan(v)))`。
5. `xlsxwrite`/`xlsxread` 写读矩阵并打印 `sheetnames`。
6. `dlmread` 读自建 `,` 分隔文件（临时）。
7. `timetable` + `retime` 最近邻重采样并打印 `Data`。
8. `isoutlier` 检出 `[1 2 3 100]` 异常点并 `rmoutliers`。
9. `innerjoin` 合并两张带公共键的表并检查行数。
10. `fopen`/`fprintf`/`fclose`/`fileread` 文本写读。

## 附录 I：CSV 与 MAT 细节

- `readmatrix`：自动按逗号/空白分隔；每行等宽；缺失 → NaN。
- `writematrix`：默认逗号分隔；保留浮点数值。
- `readtable`：第一条非数值行作表头；列类型推断为数值。
- `writetable`：先写表头行再写各列数据。
- 空文件：`readmatrix` 返回 `[]`（0×0）。
- `save('x.mat', 'A', 'B')`：变量名作为字符串参数；`load` 读回。
- v7.3 只读；v5/v6/v7 读写均可；`-v7` 压缩容器（miCOMPRESSED）。

## 附录 J：验证命令

```sh
./target/release/adytum oracle run --suite io --json
./target/release/adytum oracle run --suite table --json
./target/release/adytum oracle run --suite formats --json
```

- `io` 50 例、`table` 11 例、`formats` 15 例均为验收口径。

## 附录 K：常见任务脚本

```matlab
% 1) CSV 列均值
M = readmatrix('data.csv');
disp(mean(M, 1));

% 2) 筛选后写回
keep = M(:, 1) > 0;
writematrix(M(keep, :), 'out.csv');

% 3) 写 JSON 再读回
j = jsonencode(struct('a', 1, 'b', 2));
o = jsondecode(j);
disp(o.a + o.b);
```
