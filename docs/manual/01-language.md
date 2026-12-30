# 01 语言与类型

本章描述 Adytum 的 `.m` 语言语法、数据类型、控制流、函数、对象与异常。
所有例子都可以用 `adytum eval "..."` 或 `adytum run file.m` 直接复跑。

## 1. 文件与语句

- 脚本文件：以普通语句开头，可包含局部函数（`function ... end` 放在脚本末尾）。
- 函数文件：以 `function` 开头，文件名与主函数名一致（搜索路径上解析）。
- 语句分隔：换行或 `;`；行末 `;` 抑制回显；`,` 也可分隔（矩阵内除外）。
- 注释：`% 行注释`；块注释 `%{ ... %}`。
- 续行：`...` 放在行尾，表达式在下一行继续。
- 大小写敏感（与 MATLAB 相同的命名规则：字母开头，接字母/数字/下划线）；
  支持中文标识符（Unicode 字母）。
- 字符串：`'...'`（转义用 `''`）或 `"..."`；`+` 对 string 做拼接。

## 2. 数值类型

| 类型 | 说明 | 示例 |
|---|---|---|
| `double` | 默认数值类型，f64 | `x = 3.14` |
| `single` | 单精度（`single(x)`） | `single(1.5)` |
| `int8/16/32/64`、`uint8/16/32/64` | 整数（饱和转换） | `int32(7)` |
| `logical` | 布尔（`true`/`false`） | `x > 2` |
| `complex` | `complex(a, b)` 或 `3 + 4i` | `abs(3 + 4i)` |

- 所有数值数组都是**列主序**（column-major）的多维数组。
- 标量是 1×1 数组；`size` 返回 `[rows cols ...]`；`numel`/`length`/`ndims` 可用。
- `NaN`、`Inf`、`-Inf`、`eps`、`pi`、`i`/`j` 为内建常量。
- 数值字面量：`1`、`1.5`、`.5`、`1e-3`、`3.14i`（复数字面量）。

## 3. 运算符

### 3.1 算术

- 矩阵：`+` `-` `*` `/` `\` `^`
- 逐元素：`.*` `./` `.\` `.^`
- 一元：`+x` `-x` `'`（共轭转置）、`.'`（转置）

### 3.2 关系与逻辑

- 关系：`==` `~=` `~=`（也写 `!=`）`<` `<=` `>` `>=`
- 逻辑：`&` `|` `&&` `||` `~`
- `&&`/`||` 短路；`&`/`|` 逐元素。

### 3.3 冒号与范围

- `a:b`（步长 1）、`a:s:b`（含端点的按步长范围）
- 冒号作为全下标：`A(:, 2)`、`A(1, :)`
- `A(:)` 线性化（列主序）；`A(:) = v` 批量赋值。

## 4. 数组与索引

- 构造：`[1 2; 3 4]`（空格/逗号分列，`;` 或换行分行）、`zeros`、`ones`、`eye`、
  `linspace`、`colon`、`rand`/`randn`、`reshape`、`repmat`。
- 索引：`A(i)`（线性）、`A(i, j)`（二维）、`A(i, j, k, ...)`（N 维）。
- `end` 在索引中表示该维长度：`A(end)`、`A(end-1:end)`。
- 逻辑索引：`x(x > 2)`、`x(mask) = 0`（掩码必须与维度匹配）。
- 删除：`A(2, :) = []`（删除行）。
- 自动增长：`x(end+1) = v`；`A(3, 4) = 1` 会把缺的元素补 0。
- 越界读：报 `Adytum:IndexOutOfBounds`。
- 索引数组（`A([1 3], :)`）、重复索引、`:` 全维选择均支持。

## 5. 赋值与变量

- 赋值：`x = expr`；`x += 1` 形式的复合赋值也支持（`+= -= *= /=`）。
- 多输出：`[a, b] = f(x)`；`~` 丢弃输出：`[~, idx] = max(v)`。
- `ans`：无赋值表达式的默认结果。
- `who`/`whos`/`clear`/`clearvars` 管理工作区；`exist(name)` 查询是否已定义。
- `delete`/`isvarname` 等辅助函数。

## 6. 控制流

```
if cond ... elseif cond ... else ... end
for k = expr ... end          % 范围或数组（数组按列迭代）
while cond ... end
switch x ... case v ... otherwise ... end
try ... catch err ... end
break; continue; return
parfor k = 1:n ... end        % 1.x 顺序执行（ADR 0017）
```

- `if` 条件要求标量真值（非零为真）。
- `switch` 的 `case` 用 `isequal`/`strcmp` 语义。
- `for` 的迭代变量可以是范围 `1:n`、`1:s:n` 或任意数组（按列）。
- `try/catch` 捕获 `MException` 风格 struct（字段 `message`/`identifier`）。

## 7. 函数

### 7.1 定义与调用

```
function [y1, y2] = name(x1, x2)
% 文档字符串（首段会被 help 读出）
...
end
```

- 多输出：`[a, b] = f(x)`；输出数量由调用侧决定（`nargout`）。
- `nargin` / `nargout` 在函数体内可用（帧局部；`nargout(fh)` 查句柄参数数）。
- `varargin` / `varargout`：可变参数。
- `narginchk(lo, hi)` / `nargoutchk`：参数个数检查。
- 局部函数：放在脚本/函数末尾，仅对同文件可见。
- 匿名函数：`f = @(x) x.^2 + 1`；函数句柄 `@sin`；`func2str`/`str2func`。
- 递归：支持自递归（标量 JIT 亦可编译自递归）。
- `global x`：全局变量；`persistent y`：持久变量。
- `arguments` 块（N-V 参数与默认值）支持基本用法。

### 7.2 默认参数与校验

- 缺省参数用 `if nargin < k, x = default; end`。
- 校验内置：`validateattributes`、`mustBeNumeric`/`mustBePositive` 等。

## 8. 结构体、cell 与表

- 结构体：`s.a = 1; s('b')` 字段读写；`struct(...)`、`isfield`、`fieldnames`、
  `rmfield`、`orderfields`。
- 结构数组：`s(1).x = 1; s(2).x = 2`；支持索引赋值与字段广播。
- dynamic field：`s.(name)` 读取、`s.(name) = v` 赋值。
- cell：`{...}` 构造、`c{1}`、`c(1)` 索引、`cellfun`、`cell2mat`、`num2cell`。
- table：`table([1;2], ..., 'VariableNames', {'A', 'B'})`；`height/width`、`T.A`、`T(1, :)`、
  `table2array/array2table`、`table2struct/struct2table`、`table2cell/cell2table`、
  `groupsummary`、`innerjoin`/`outerjoin`、`rowfun`。
- 字符串数组与 char 数组不同：`class("abc") == "string"`，`class('abc') == "char"`。

## 9. 面向对象（classdef）

```
classdef Point
  properties
    x = 0
  end
  methods
    function obj = Point(x)
      obj.x = x;
    end
    function y = double(obj)
      y = obj.x;
    end
  end
end
```

- 值类与 `handle` 类（`classdef X < handle` 共享对象）。
- `properties`（含默认值）、`methods`、`methods (Static)`、`events`、`enumeration`。
- 访问修饰符：`public`/`protected`/`private`（`AccessViolation` 错误）。
- 继承：`classdef Child < Parent`；`isa(obj, 'Parent')`、`isobject`、`class`。
- 运算符重载通过同名方法（`plus`、`mtimes`、`subsref`/`subsasgn` 等）。
- `containers.Map` 与 `dictionary` 是标准库类。

## 10. 日期、分类与文本

- `datetime`：struct（`Year/Month/Day/Hour/Minute/Second/TimeZone/Format`），
  `datetime('2026-03-15')`、`datenum`/`datevec`/`datestr`、`dateshift`、
  `weekday`、`eomday`；`datetime + caldays/calmonths/calyears` 支持。
- `duration`：`duration(h, m, s)`，字段 `Seconds`；`seconds/minutes/hours/days`。
- `categorical`：`categorical({'a','b'})`、`categories`、`countcats`、`addcats`、
  `iscategorical`；`c == 'a'` 返回逻辑。
- 文本函数：`strcmp`、`strfind`、`strrep`、`strsplit`、`strjoin`、`strtrim`、
  `upper/lower`、`contains`、`startsWith`、`endsWith`、`regexp`、`regexprep`、
  `sprintf`、`num2str`、`str2double`、`mat2str`、`jsonencode/jsondecode`。

## 11. 异常

- 抛出：`error('Adytum:InvalidArgument', 'message')` 或 `error('msg')`。
- 捕获：`try ... catch err ... end`；`err.message` / `err.identifier`。
- 诊断字段：错误带 `file:line:col`；`adytum --trace-errors run f.m` 追加调用栈。
- 错误码见 `docs/errors.md`（A 码语法、E 码运行时、`Adytum:*` 标识）。
- 常见错误：`UndefinedFunction`、`IndexOutOfBounds`、`DimensionMismatch`、
  `InvalidArgument`、`NotEnoughInputs`、`TooManyOutputs`。

## 12. 与 MATLAB 的主要差异

- `load(file)` 总是把内容赋值为变量（不返回结构体），见 `docs/compat.md`。
- `#` 注释不接受，使用 `%`。
- `.mlx` 不执行（文件级 `formats` 解析）。
- `parfor` 顺序执行、`gpuArray` CPU 模拟、无 GUI 窗口（1.x 定案）。
- 字符串比较和拼接以本文件的规则为准。

## 13. 小练习（可运行）

1. `A = magic(4); disp(trace(A));`
2. `s = 0; for k = 1:10; s = s + k; end; disp(s)`
3. `f = @(x) x.^2 + 1; disp(f(3));`
4. `c = categorical({'x','y','x'}); disp(countcats(c));`
5. `t = datetime('2026-01-31') + calmonths(1); disp([t.Month t.Day]);`
6. `[a, b] = size(reshape(1:6, 2, 3)); disp([a b]);`
7. `m = containers.Map(); m('k') = 3; disp(m('k'));`
8. `d = dictionary(); d('a') = 5; disp(d('a'));`
9. `try; error('Adytum:InvalidArgument', 'bad'); catch e; disp(e.identifier); end`
10. `disp(strjoin({'a','b'}, '-'));`

## 附录 A：关键字一览

| 关键字 | 用途 |
|---|---|
| `if` / `elseif` / `else` / `end` | 条件 |
| `for` / `parfor` / `while` | 循环 |
| `switch` / `case` / `otherwise` | 分支 |
| `try` / `catch` | 异常 |
| `break` / `continue` / `return` | 控制转移 |
| `function` | 函数定义 |
| `classdef` / `properties` / `methods` / `events` / `enumeration` | 类定义 |
| `global` / `persistent` | 变量作用域 |
| `arguments` | 参数声明块 |
| `end` 在索引中 | 维度长度 |

## 附录 B：运算符优先级（高 → 低）

1. `()`（下标/函数调用）、`.`（字段）
2. `'` `.'` `.^` `^`（幂/转置）
3. 一元 `+` `-` `~`
4. `*` `/` `\` `.*` `./` `.\`
5. `+` `-`
6. `:`（冒号）
7. `< <= > >= == ~=`
8. `&`
9. `|`
10. `&&`
11. `||`
12. `=`

## 附录 C：类型判断函数

- 数值：`isnumeric`、`isreal`、`iscomplex`（否→`isreal`）、`isscalar`、`isvector`、
  `ismatrix`、`isrow`、`iscolumn`。
- 文本：`ischar`、`isstring`、`iscellstr`。
- 容器：`iscell`、`isstruct`、`istable`、`issparse`、`islogical`。
- 对象：`isobject`、`ishandle`、`isgraphics`、`isa`。
- 其它：`isempty`、`isnan`、`isinf`、`isfinite`、`isfield`、`isKey`、`isfile`、
  `isfolder`、`isabsolute`、`isprime`、`isdeployed`、`ismcc`、`iscategorical`。

## 附录 D：常用内置函数分类

- 数组构造：`zeros`、`ones`、`eye`、`linspace`、`repmat`、`reshape`、`cat`、
  `horzcat`、`vertcat`、`kron`、`diag`、`tril`、`triu`、`magic`、`toeplitz`、
  `hilb`、`hankel`、`vander`、`pascal`、`compan`。
- 数组查询：`size`、`numel`、`length`、`ndims`、`find`、`any`、`all`、`nnz`。
- 统计：`sum`、`prod`、`mean`、`median`、`mode`、`std`、`var`、`min`、`max`、
  `cumsum`、`cumprod`、`cummax`、`cummin`、`sort`、`sortrows`、`unique`。
- 线性代数：`det`、`inv`、`pinv`、`rank`、`trace`、`norm`、`cond`、`lu`、`qr`、
  `chol`、`svd`、`expm`、`sqrtm`、`\`。
- 数学：`abs`、`sqrt`、`exp`、`log`、`log2`、`log10`、`sin`、`cos`、`tan`、
  `atan2`、`sinh`、`cosh`、`tanh`、`floor`、`ceil`、`round`、`fix`、`mod`、`rem`、
  `gamma`、`erf`、`nthroot`、`factorial`、`primes`、`gcd`、`lcm`。
- 集合：`unique`、`union`、`intersect`、`setdiff`、`setxor`、`ismember`、
  `ismembertol`、`uniquetol`。
- 文本：见 §10。
- 文件：`fopen`、`fclose`、`fread`、`fprintf`、`fscanf`、`dir`、`mkdir`、
  `rmdir`、`delete`、`copyfile`、`movefile`、`fileread`、`filewrite`、`isfile`、
  `isfolder`、`fullfile`、`fileparts`、`tempname`、`tempdir`。
- 绘图：`figure`、`plot`、`scatter`、`bar`、`histogram`、`surf`、`mesh`、
  `subplot`、`title`、`xlabel`、`ylabel`、`legend`、`saveas`、`print`、
  `exportgraphics`（详见 `docs/manual/03-plotting.md`）。

## 附录 E：索引与容量细节

- 空数组：`[]` 是 `0x0` double；`isempty([]) == true`。
- 标量扩展：`A(2) = 5` 把 `A` 扩成 1×2，`A(1)` 补 0。
- 删除卡片：`A(i) = []` 删除元素（线性）或行/列（二维）。
- `end` 只可在索引表达式内使用。
- 逻辑掩码赋值：`A(mask) = []` 删除；`A(mask) = v` 要求 `v` 为标量或与真值数匹配。
- 多维：`size(A)` 返回行向量；`ndims(A) >= 2`（至少二维）。

## 附录 F：作用域规则

- 函数拥有独立工作区；不共享调用方变量（除嵌套函数 copy-in/copy-out 规则）。
- `global` 声明的变量在所有声明处共享。
- `persistent` 变量在函数多次调用间保留。
- 脚本与调用者共享基础工作区（`eval`/`evalc` 亦然）。
- 闭包（匿名函数捕获）：创建时按值捕获变量。

## 附录 G：空白与字面量细节

- `[1 -2]` 是 1×2；`[1 - 2]` 是 1×1（空格影响矩阵字面量拆分，见 `docs/compat.md`）。
- `'` 字符串转义：`'it''s'` → `it's`。
- `...` 续行必须放在行尾（运算符前后都可）。
- 分号结尾抑制输出；逗号结尾仍显示。

## 附录 H：常见错误与修复

| 错误码 | 原因 | 修复 |
|---|---|---|
| `Adytum:UndefinedFunction` | 函数/变量未定义 | 检查拼写、路径、`exist` |
| `Adytum:IndexOutOfBounds` | 索引超界 | 检查 `end` 与范围 |
| `Adytum:DimensionMismatch` | 元素个数不匹配 | 用 `size` 打印维度 |
| `Adytum:InvalidArgument` | 参数类型/取值非法 | 读错误消息提示 |
| `Adytum:NotEnoughInputs` | 参数不足 | 检查函数签名 |
| `Adytum:TooManyOutputs` | 输出过多 | 检查调用形式 |
| `Adytum:NonExistentField` | 字段不存在 | `fieldnames` |
| `Adytum:SingularMatrix` | 矩阵奇异 | 检查可逆性 |
| `A203` | 定界符未闭合 | 检查括号/方括号 |
| `A206` | 缺 end | 补齐块结束 |

## 附录 I：快速语法对照（MATLAB 相同，可直接复用）

- 写脚本：直接写语句；用局部函数收尾。
- 写函数：`function y = f(x) ... end`，支持 `nargin`/`nargout`/`varargin`。
- 向量化：`x .* y ./ z`、`A * B`、`A \ b`。
- 统计：`[m, i] = max(v)`；`[s, ix] = sort(v)`；`[coef, S, V] = svd(A)`。
- 控制：`if/elseif/else/end`、`for k = 1:n ... end`、`while`。
