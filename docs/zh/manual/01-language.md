# 01 语言与类型（中文）

本章描述 Adytum 的 `.m` 语言语法、数据类型、控制流、函数、对象与异常。

## 1. 文件与语句

- 脚本文件：以普通语句开头，可含局部函数（`function ... end`，放文末）。
- 函数文件：以 `function` 开头，文件名与主函数一致。
- 语句分隔：换行或 `;`；行末 `;` 抑制回显；`,` 也可分隔（矩阵内除外）。
- 注释：`% 行注释`；块注释 `%{ ... %}`。
- 续行：行尾 `...`。
- 命名：字母开头，接字母/数字/下划线；支持中文标识符。
- 字符串：`'...'`（`''` 转义）或 `"..."`；`+` 对 string 做拼接。

## 2. 数值类型

| 类型 | 说明 | 示例 |
|---|---|---|
| `double` | 默认，f64 | `x = 3.14` |
| `single` | 单精度 | `single(1.5)` |
| `int8/16/32/64`、`uint8/16/32/64` | 整数（饱和转换） | `int32(7)` |
| `logical` | 布尔 | `x > 2` |
| `complex` | 复数 | `complex(1, 2)`、`3 + 4i` |

- 数组为列主序（column-major）多维数组；标量是 1×1。
- `NaN`、`Inf`、`-Inf`、`eps`、`pi`、`i`/`j` 为内建常量。
- 数值字面量：`1`、`1.5`、`.5`、`1e-3`、`3.14i`。

## 3. 运算符

### 3.1 算术

- 矩阵：`+` `-` `*` `/` `\` `^`
- 逐元素：`.*` `./` `.\` `.^`
- 一元：`+x` `-x` `'` `.'`

### 3.2 关系与逻辑

- 关系：`==` `~=` `!=` `<` `<=` `>` `>=`
- 逻辑：`&` `|` `&&` `||` `~`；`&&`/`||` 短路

### 3.3 冒号与范围

- `a:b`、`a:s:b`；`A(:, 2)`、`A(1, :)`；`A(:)` 线性化（列主序）。

## 4. 数组与索引

- 构造：`[1 2; 3 4]`、`zeros`、`ones`、`eye`、`linspace`、`rand`、`reshape`、`repmat`。
- 索引：`A(i)`、`A(i, j)`、`A(i, j, k)`；`end` 表示该维长度。
- 逻辑掩码：`x(x > 2)`、`x(mask) = 0`。
- 删除：`A(2, :) = []`。
- 自动增长：`x(end+1) = v`；`A(3, 4) = 1` 缺项补 0。
- 越界读：`Adytum:IndexOutOfBounds`。
- 支持索引数组（`A([1 3], :)`）与重复索引。

## 5. 赋值与变量

- `x = expr`；复合赋值 `+= -= *= /=`。
- 多输出：`[a, b] = f(x)`；`~` 丢弃输出：`[~, idx] = max(v)`。
- `ans`：无赋值表达式的结果。
- `who`/`whos`/`clear`/`clearvars`；`exist(name)`。

## 6. 控制流

```
if cond ... elseif ... else ... end
for k = expr ... end
while cond ... end
switch x ... case v ... otherwise ... end
try ... catch err ... end
break; continue; return
parfor k = 1:n ... end        % 1.x 顺序执行（ADR 0017）
```

- `if` 条件要求标量真值。
- `switch` 的 `case` 用 `isequal`/`strcmp` 语义。
- `for` 迭代范围或数组（按列）。
- `try/catch` 捕获 `MException` 风格 struct（`message`/`identifier`）。

## 7. 函数

```
function [y1, y2] = name(x1, x2)
% 文档字符串（首段会被 help 读出）
...
end
```

- 多输出由调用侧决定（`nargout`）。
- `nargin`/`nargout` 在函数体中可用（帧局部）。
- `varargin`/`varargout`；`narginchk`/`nargoutchk`。
- 局部函数：同文件可见。
- 匿名函数 `@(x) x.^2 + 1`；句柄 `@sin`；`func2str`/`str2func`。
- 递归：支持（标量 JIT 亦可编译自递归）。
- `global x`、`persistent y`；`arguments` 块支持基本用法。

## 8. 结构体、cell 与表

- 结构体：`s.a`、`s.('b')`、`struct(...)`、`isfield`、`fieldnames`、`rmfield`。
- 结构数组：`s(1).x`、字段赋值广播。
- dynamic field：`s.(name)`。
- cell：`{...}`、`c{1}`、`c(1)`、`cellfun`、`cell2mat`、`num2cell`。
- table：`table([1;2], 'VariableNames', {'A'})`、`height/width`、`table2array`、`table2struct`、
  `table2cell`、`groupsummary`、`innerjoin`/`outerjoin`、`rowfun`。
- `class("abc") == "string"`；`class('abc') == "char"`。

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
  end
end
```

- 值类与 `handle` 类（`classdef X < handle`）。
- `properties`/`methods`/`methods (Static)`/`events`/`enumeration`。
- `public`/`protected`/`private`（违反报 `AccessViolation`）。
- 继承：`classdef Child < Parent`；`isa`、`isobject`、`class`。
- 运算符重载（`plus`、`subsref`/`subsasgn` 等）。
- `containers.Map`、`dictionary` 为标准库类。

## 10. 日期、分类与文本

- `datetime`：struct（`Year/Month/Day/Hour/Minute/Second/TimeZone/Format`）。
- `datenum`/`datevec`/`datestr`、`dateshift`、`weekday`、`eomday`。
- `datetime + caldays/calmonths/calyears`；月末夹取。
- `duration(h, m, s)`，字段 `Seconds`。
- `categorical`：`categories`、`countcats`、`addcats`、`iscategorical`。
- 文本：`strcmp`、`strfind`、`strrep`、`strsplit`、`strjoin`、`strtrim`、
  `upper/lower`、`contains`、`startsWith`、`endsWith`、`regexp`、`regexprep`、
  `sprintf`、`num2str`、`str2double`、`mat2str`、`jsonencode/jsondecode`。

## 11. 异常

- 抛出：`error('Adytum:InvalidArgument', 'msg')` 或 `error('msg')`。
- 捕获：`try ... catch err ... end`；`err.message`/`err.identifier`。
- 诊断带 `file:line:col`；`--trace-errors` 追加调用栈。
- 错误码见 `docs/errors.md`。

## 12. 与 MATLAB 的主要差异

- `load(file)` 总是赋值变量（不返回结构体）。
- `#` 注释不接受（用 `%`）。
- `.mlx` 不执行（文件级解析）。
- `parfor` 顺序执行、`gpuArray` CPU 模拟、无 GUI（1.x 定案）。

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
| `if / elseif / else / end` | 条件 |
| `for / parfor / while` | 循环 |
| `switch / case / otherwise` | 分支 |
| `try / catch` | 异常 |
| `break / continue / return` | 控制转移 |
| `function` | 函数定义 |
| `classdef / properties / methods / events / enumeration` | 类定义 |
| `global / persistent` | 变量作用域 |
| `arguments` | 参数声明块 |

## 附录 B：运算符优先级（高 → 低）

1. `()`、`.`（字段）
2. `'` `.'` `.^` `^`
3. 一元 `+` `-` `~`
4. `*` `/` `\` `.*` `./` `.\`
5. `+` `-`
6. `:`
7. `< <= > >= == ~=`
8. `&`
9. `|`
10. `&&`
11. `||`
12. `=`

## 附录 C：类型判断函数

- 数值：`isnumeric`、`isreal`、`isscalar`、`isvector`、`ismatrix`、`isrow`、`iscolumn`。
- 文本：`ischar`、`isstring`、`iscellstr`。
- 容器：`iscell`、`isstruct`、`istable`、`issparse`、`islogical`。
- 对象：`isobject`、`ishandle`、`isgraphics`、`isa`。
- 其它：`isempty`、`isnan`、`isinf`、`isfinite`、`isfield`、`isKey`、`isfile`、
  `isfolder`、`isprime`、`isdeployed`、`ismcc`、`iscategorical`。

## 附录 D：常用内置分类

- 构造：`zeros ones eye linspace repmat reshape cat horzcat vertcat kron diag tril triu magic toeplitz hilb hankel vander pascal compan`。
- 查询：`size numel length ndims find any all nnz`。
- 统计：`sum prod mean median mode std var min max cumsum cumprod cummax cummin sort sortrows unique`。
- 线代：`det inv pinv rank trace norm cond lu qr chol svd expm sqrtm \`。
- 数学：`abs sqrt exp log log2 log10 sin cos tan atan2 sinh cosh tanh floor ceil round fix mod rem gamma erf nthroot factorial primes gcd lcm`。
- 集合：`unique union intersect setdiff setxor ismember ismembertol uniquetol`。
- 文件：`fopen fclose fread fprintf fscanf dir mkdir rmdir delete copyfile movefile fileread filewrite isfile isfolder fullfile fileparts tempname tempdir`。
- 绘图：`figure plot scatter bar histogram surf mesh subplot title xlabel ylabel legend saveas print exportgraphics`。

## 附录 E：索引与容量细节

- 空数组：`[]` 是 `0x0` double。
- 标量扩展：`A(2) = 5` 扩成 1×2（缺项补 0）。
- 删除卡片：`A(i) = []`、`A(2, :) = []`。
- `end` 仅可在索引表达式中使用。
- 逻辑掩码赋值要求标量或与真值数匹配。

## 附录 F：作用域规则

- 函数拥有独立工作区。
- `global` 变量在所有声明处共享。
- `persistent` 变量跨调用保留。
- 脚本与调用者共享基础工作区。
- 匿名函数按值捕获变量（创建时）。

## 附录 G：空白与字面量细节

- `[1 -2]` 是 1×2；`[1 - 2]` 是 1×1（空格影响拆分）。
- `'it''s'` → `it's`。
- `...` 续行放在行尾。
- 行末 `;` 抑制输出，`,` 仍显示。

## 附录 H：常见错误与修复

| 错误码 | 原因 | 修复 |
|---|---|---|
| `Adytum:UndefinedFunction` | 函数/变量未定义 | 拼写、路径、`exist` |
| `Adytum:IndexOutOfBounds` | 索引越界 | `end`/范围 |
| `Adytum:DimensionMismatch` | 维度不匹配 | `size` 打印 |
| `Adytum:InvalidArgument` | 参数非法 | 读消息提示 |
| `Adytum:NotEnoughInputs` | 参数不足 | 检查签名 |
| `Adytum:TooManyOutputs` | 输出过多 | 检查调用形式 |
| `Adytum:NonExistentField` | 字段不存在 | `fieldnames` |
| `Adytum:SingularMatrix` | 矩阵奇异 | 检查可逆性 |
| `A203` | 定界符未闭合 | 检查括号 |
| `A206` | 缺 end | 补齐块结束 |

## 附录 I：常见语法写法对照

| 目标 | 写法 |
|---|---|
| 定义函数 | `function y = f(x) ... end` |
| 匿名函数 | `f = @(x) x.^2 + 1` |
| 向量化 | `x .* y ./ z`、`A * B`、`A \ b` |
| 多输出 | `[s, i] = sort(v)`、`[c, S, V] = svd(A)` |
| 条件 | `if c ... elseif c2 ... else ... end` |
| 循环 | `for k = 1:n ... end`、`while c ... end` |
| 分支 | `switch x; case 1; ...; otherwise; ...; end` |
| 异常 | `try ... catch e ... end` |
| 结构体 | `s.a = 1`、`s.(name)` |
| cell | `c = {1, 'a'}`、`c{1}` |
| 表 | `T = table([1;2], 'VariableNames', {'A'})`、`T.A` |
| 类 | `classdef C ... end` |
| 函数句柄调用 | `f(x)` 或 `feval(f, x)` |

## 附录 J：函数句柄与回调

- 句柄：`@sin`（内置）、`@(x) x + 1`（匿名）、`@myfun`（本地/文件函数）。
- 传给 `cellfun`/`arrayfun`/`cellfun(@numel, c)`。
- `func2str(f)` → 字符串；`str2func('sin')` → 句柄。
- `nargin(fh)` / `nargout(fh)`：句柄参数/输出数查询（如实现）。
- 闭包捕获：匿名函数创建时按值捕获。
- 示例：`f = @(a) a(1) * a(2); disp(f([2 3]));`

## 附录 K：常见问题（语言相关）

- **为什么 `[1 -2]` 是 1×2？** 空格分隔元素；`1 - 2` 是减法（1×1）。
- **`x(end+1) = v` 很慢？** 预分配 `x = zeros(1, n)` 再填充。
- **`f(x)` 和 `f x` 区别？** 两者等价（命令语法），但 `f(x)` 更明确。
- **是否支持三元运算符？** 不支持；用 `if` 或 `c * a + ~c * b`。
- **字符串用单引号还是双引号？** 单引号是 char，双引号是 string。
- **`sum(A)` 方向是？** 默认按列（`sum(A, 1)`）。
- **`disp` 与 `fprintf` 区别？** `disp` 自动换行/格式化；`fprintf` 需格式串。
- **`end` 在函数和索引里含义？** 函数块结束 vs 该维长度（索引内）。

## 附录 L：验证方式

```sh
./target/release/adytum eval "disp(2+3)"
./target/release/adytum run examples/ex01_numeric_iteration.m
./target/release/adytum oracle run --suite lang --json
./target/release/adytum oracle run --suite syntax --json
```

- `lang` 套件覆盖语言语义用例；`syntax` 覆盖语法正确用例；
  `syntax-errors` 覆盖必须报错的 7 个用例。
