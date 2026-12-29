# 06 错误、诊断与调试

本章覆盖错误模型、语法诊断（A 码）、运行时错误（`Adytum:*` / E 码）、诊断命令、
`--trace-errors`、测试与黄金语料校验、常见错误修复表。

## 1. 错误模型

- 运行时错误携带 identifier（如 `Adytum:InvalidArgument`）与 message。
- 位置：解析/编译期带 `file:line:col`；运行时由语句起始 span 映射到行。
- 异常对象：`try … catch e … end` 中 `e.message` / `e.identifier`。
- 抛出：`error('Adytum:InvalidArgument', '消息')` 或 `error('消息')`。
- 未捕获错误：CLI 以非零退出码结束并打印 `adytum: <id>: <message>`（带位置）。
- `MException` 结构字段：`identifier`、`message`、`stack`。

## 2. 语法诊断（A 码）

| 码 | 含义 | 典型触发 |
|---|---|---|
| `A101` | 无效字符 | 非法字符（如未支持的符号） |
| `A102` | 字符串未结束 | 少一个 `'`/`"` |
| `A103` | 数字字面量格式错误 | `1.2.3`、`1e` |
| `A104` | 块注释未结束 | `%{` 没有 `%}` |
| `A201` | 意外的记号 | 多余的运算符 / 括号错位 |
| `A202` | 缺少期望的记号或结构 | 缺少 `=`、`)` 等 |
| `A203` | 未闭合的定界符 | `[1 2`、`(1+2` |
| `A204` | 缺少语句分隔符 | `x=1 y=2` 同行 |
| `A205` | 赋值目标无效 | `1 = x` |
| `A206` | 代码块缺少 end | `if …` 后无 `end` |
| `A207` | 多余的块结束符 | 孤立的 `end` |
| `A208` | 无效的函数头 | `function` 后缺少函数名 |
| `A209` | switch 中 case 之前有文本 | `switch x; disp(1); case 1` |

- 全部 A 码在 `docs/errors.md` 的「Syntax diagnostics」表中（验证脚本断言二者同步）。
- `adytum parse file.m` 打印语法诊断；`adytum check file.m` 同。
- 语法错误类：`Adytum:Syntax`（诊断消息为 `<code>: <message>`）。

## 3. 运行时错误标识（节选）

| 标识 | 含义 | 修法 |
|---|---|---|
| `Adytum:InvalidArgument` | 参数无效 | 检查类型/取值与消息提示 |
| `Adytum:InvalidCall` | 调用形式无效 | 检查参数个数/用法 |
| `Adytum:UndefinedFunction` | 未定义函数或变量 | `exist`；拼写/路径 |
| `Adytum:UndefinedMethod` | 未定义方法 | 检查类方法/大小写 |
| `Adytum:UndefinedVariable` | 未定义变量 | 先赋值 |
| `Adytum:IndexOutOfBounds` | 索引越界 | 用 `size` 与 `end` |
| `Adytum:IndexMask` | 逻辑掩码长度不匹配 | 掩码与维度同形 |
| `Adytum:DimensionMismatch` | 维度不匹配 | `size` 检查 |
| `Adytum:DimensionsMismatch` | 同上（另一路径） | 同上 |
| `Adytum:InvalidOperand` | 不支持的操作数类型 | 检查类型/比较运算 |
| `Adytum:NotEnoughInputs` | 输入不足 | 检查函数签名 |
| `Adytum:TooManyInputs` | 输入过多 | 同上 |
| `Adytum:TooManyOutputs` | 输出过多 | 检查调用形式 |
| `Adytum:UnassignedOutput` | 输出未赋值 | 每个输出路径赋值 |
| `Adytum:NonExistentField` | 字段不存在 | `fieldnames` |
| `Adytum:InvalidField` | 字段名无效 | 字段名规则 |
| `Adytum:InvalidAssignment` | 赋值无效 | 检查左值 |
| `Adytum:AssignmentSize` | 赋值尺寸不匹配 | 左侧容量 |
| `Adytum:AccessViolation` | 访问修饰符限制 | 用 public 访问 |
| `Adytum:AssertionFailed` | assert 失败 | 条件检查 |
| `Adytum:CellIndex` | cell 索引错误 | `{}`/`()` 的区别 |
| `Adytum:ReshapeError` | reshape 元素数不匹配 | 维积 == numel |
| `Adytum:SingularMatrix` | 矩阵奇异 | 检查可逆性 |
| `Adytum:RankDeficient` | 矩阵秩亏 | 条件数/伪逆 |
| `Adytum:CholeskyNotPD` | 矩阵非正定 | chol 需对称正定 |
| `Adytum:ComplexOrdering` | 复数不能排序 | 用 `abs`/`real` 排序 |
| `Adytum:MaxRecursion` | 递归过深 | 检查终止条件 |
| `Adytum:StepLimit` | 执行步数超限（fuzz） | 检查循环终止 |
| `Adytum:OutOfMemory` | 内存不足 | 降低规模 |
| `Adytum:FileNotFound` / `FileOpen` / `FileRead` / `FileWrite` | 文件 IO | 路径/权限 |
| `Adytum:FormatError` | 文件格式错误 | `adytum formats inspect` |
| `Adytum:MatFormat` / `MatUnsupported` / `MatIo` | MAT 相关 | 检查格式版本 |
| `Adytum:Xlsx` | xlsx 相关 | 文件是否为 zip |
| `Adytum:InvalidJSON` | JSON 解析失败 | 检查文本 |
| `Adytum:Jit` | JIT 编译错误 | `--jit off` 复现对比 |
| `Adytum:InvalidDate` | 日期解析失败 | 用 YYYY-MM-DD |
| `Adytum:Unsupported` | 特性不支持 | 查 compat 表 |
| `Adytum:TableDimensionMismatch` | 表列长度不一致 | 检查各列行数 |
| `Adytum:UnknownTableVariable` | 未知列名 | `height/width` 与列名 |
| `Adytum:OracleCase` / `OracleGolden` / `OracleIo` | oracle 运行问题 | 检查语料/黄金值 |
| `Adytum:UnknownSuite` | 未知 oracle 套件 | `oracle run --suite` 列名 |
| `Adytum:Internal` | 内部错误 | 提交 issue 附复现 |

- 完整清单（含 E 码映射）见 `docs/errors.md`。

## 4. 诊断命令

```sh
adytum parse file.m         # 仅语法诊断
adytum check file.m         # 语法 + 语义检查
adytum lint file.m          # 语法 + 文本级检查（自赋值/未用变量等）
adytum fmt [--check] file.m # 规范化空白（tab→4 空格、去行尾空白）
adytum --trace-errors run file.m   # 错误附加调用栈
```

- `lint` 输出 `file:line:col` 形式的问题定位。
- `fmt --check` 会在需要重排时返回非 0。
- `--trace-errors` 对嵌套函数显示 `at inner` / `at outer` 等栈行。

## 5. 错误示例与修复

### 5.1 未定义函数

```matlab
result = missing_fn(1);   % Adytum:UndefinedFunction
```

修复：检查拼写；`addpath` 或 `exist('name')`；注意搜索路径。

### 5.2 索引越界

```matlab
A = [1 2 3];
x = A(5);                 % Adytum:IndexOutOfBounds
```

修复：用 `numel(A)`/`end` 检查。

### 5.3 维度不匹配

```matlab
A = [1 2 3]; B = [1; 2];
C = A * B;               % 1x3 * 2x1 → DimensionMismatch
```

修复：`size` 检查；需要逐元素时用 `.*`。

### 5.4 未闭合括号

```matlab
x = [1 2            % A203: unclosed delimiter
```

修复：补 `]`；注意多行矩阵的续行用 `...`。

### 5.5 缺 `end`

```matlab
if x > 0
  disp(x)            % A206: block missing its end
```

修复：补 `end`。

### 5.6 语法错误在函数文件中

错误位置带 `file:line:col`，例如
`adytum: /tmp/f.m:3:5: Adytum:Syntax: A203: unclosed '['`。

## 6. 异常处理

```matlab
try
  x = str2double('abc');    % 可能返回 NaN（不抛错）
  assert(~isnan(x), 'bad number');
catch e
  disp(e.identifier);
  disp(e.message);
end
```

- `try/catch` 捕获运行时错误；`e` 是 `MException` 风格 struct。
- `rethrow(e)` 重新抛出；`lasterr`/`lastwarn` 提供最近一次错误/警告（如支持）。
- `assert(cond, msg)` 失败 → `Adytum:AssertionFailed`。

## 7. 错误码词典同步

- `docs/errors.md` 为唯一词典：A 码（语法）、`Adytum:*`（运行时）、E 码（索引）。
- `scripts/verify_claims.sh` 断言：
  - `docs/errors.md` 中 A/E 行 ≥40；
  - `crates/` 与 `stdlib/` 里出现的所有 `Adytum:*` 标识符 ⊆ 词典。
- 新增错误码时：先在词典登记，再加 `verify_claims` 检查通过。

## 8. 测试与门禁与错误相关

- `adytum oracle run --suite syntax-errors`：7 个错误用例必须报错。
- `oracle run --suite syntax`：32 个正确用例必须通过。
- `adytum run` 非零退出码用于门禁判定。
- `usability_gate` 的 U6 会跑全部 oracle 套件。

## 9. 调试技巧

- 分段注释定位（`%` 掉可疑代码块）。
- `disp` / `fprintf` 打印中间值；`whos` 看变量尺寸/类型。
- `size`/`class` 确认维度/类型（`class("abc") == "string"`）。
- `adytum --trace-errors run file.m` 查调用栈。
- JIT 相关：`ADYTUM_JIT=0`（或 `--jit off`）与默认逐个比对
  （`scripts/jit_consistency.sh`）。
- 大量数据：`adytum bench --suite big --json` 观察耗时/内存。

## 10. 常见错误速查表（按症状）

| 症状 | 可能原因 | 处理 |
|---|---|---|
| `UndefinedFunction` | 拼写/路径 | `exist`、`addpath` |
| `IndexOutOfBounds` | 下标超范围 | `end`/`size` |
| `DimensionMismatch` | 矩阵乘维度 | 用 `.*` 或转置 |
| `NonExistentField` | 字段名错 | `fieldnames` |
| `InvalidArgument` | 参数类型/取值 | 读消息提示 |
| `UndefinedVariable` | 变量未赋值 | 先赋值 |
| `AccessViolation` | private/protected | 用公开接口 |
| `SingularMatrix` | 矩阵不可逆 | `pinv` / `\` |
| `CholeskyNotPD` | 非正定 | 检查对称/特征值 |
| `InvalidDate` | 日期串非法 | `YYYY-MM-DD` |
| `FormatError` | 文件损坏 | `formats inspect` |
| `OutOfMemory` | 规模过大 | 降低数据量 |

## 11. 练习

1. 用 `try/catch` 捕获 `error('Adytum:InvalidArgument','x')` 并打印 `identifier`。
2. 用 `assert` 检查 `isequal(size(A), size(B))`。
3. 写一个语法错误脚本（缺 `end`）并用 `adytum parse` 查看 A 码。
4. 用 `--trace-errors` 打印嵌套函数错误栈。
5. 用 `lint` 找出一个自赋值/未使用变量。

## 附录 A：A 码最小复现示例

| 码 | 出错代码 |
|---|---|
| `A101` | `x = 1 @ 2`（无效字符） |
| `A102` | `s = 'abc`（字符串未结束） |
| `A103` | `x = 1.2.3`（数字字面量错误） |
| `A104` | `%{` 后无 `%}` |
| `A201` | `x = 1 + * 2`（意外记号） |
| `A202` | `x = (1 + 2`（缺少 `)`） |
| `A203` | `A = [1 2`（未闭合 `[`） |
| `A204` | `x = 1 y = 2`（缺分隔） |
| `A205` | `1 = x`（赋值目标无效） |
| `A206` | `if 1; disp(1)`（缺 end） |
| `A207` | 孤立的 `end` |
| `A208` | `function` 后没名字 |
| `A209` | `switch x; disp(1); case 1 ... end` |

## 附录 B：MException 结构字段

- `identifier`：错误标识（字符串，如 `Adytum:InvalidArgument`）。
- `message`：错误消息（字符串）。
- `stack`：调用栈（struct 数组，字段含 `file`/`name`/`line`，视实现）。
- 读取：`e.identifier`、`e.message`。
- 重新抛出：`rethrow(e)`。
- 构造：`MException('id', 'msg')` 或直接 `error(id, msg)`。

## 附录 C：诊断相关命令输出示例

```text
$ adytum parse bad.m
bad.m:1:7: A203: unclosed '['

$ adytum lint file.m
file.m:3:1: warning: variable 'x' is assigned but never used

$ adytum --trace-errors run err.m
adytum: Adytum:UndefinedFunction: undefined function or variable 'missing_fn'
  at inner
  at outer

$ adytum fmt --check file.m
adytum fmt: would reformat file.m
```

## 附录 D：常见错误与修复（自测清单）

1. `UndefinedFunction`：拼写、大小写、路径、`exist`。
2. `IndexOutOfBounds`：`size`/`end`；逻辑掩码长度。
3. `DimensionMismatch`：`.*` 与 `*` 的区别。
4. `InvalidArgument`：读消息给出的取值/类型。
5. `NonExistentField`：`fieldnames(s)`。
6. `AccessViolation`：使用 public 方法/属性。
7. `InvalidDate`：日期字符串格式 `YYYY-MM-DD`。
8. `FormatError`：`adytum formats inspect`。
9. `Xlsx`：`.xlsx` 是否 zip；`.xls` 不支持。
10. `InvalidJSON`：检查 JSON 文本。

## 附录 E：错误定位（span）机制

- 字节码带语句起点 span（`(instruction_index, source_byte_offset)`）。
- 运行时错误把指令位置映射回源行/列，形成 `file:line:col`。
- 函数内错误保留**函数单元名**与偏移（不是调用处）。
- `--trace-errors` 追加 `at <function>` 形式的调用栈。
- 语法诊断直接给出偏移与结束位置（用于编辑器诊断高亮）。

## 附录 F：错误码与文档的同步规则

- 词典唯一来源：`docs/errors.md`（A 码表 + 运行时表 + E 码表）。
- 新错误码流程：
  1. 在代码里使用 `Adytum:Xxx`；
  2. 在 `docs/errors.md` 运行时表加一行；
  3. 跑 `bash scripts/verify_claims.sh`（会检查源码码 ⊆ 词典）；
  4. 若为语法诊断，在 `crates/adytum-syntax` 里登记并在词典 A 码表补行。
- 词典行数门槛：A/E 行 ≥40（当前 43）。
- 文档更新后 `verify_claims` 会自动同步计数验证。

## 附录 G：常见问题（错误相关）

- **为什么错误里有 `adytum:` 前缀？** CLI 统一前缀 + `<identifier>: <message>`。
- **如何不让脚本因为错误退出？** 用 `try/catch` 捕获继续。
- **如何自己抛带 identifier 的错误？** `error('Adytum:MyCode', 'msg')`。
- **`assert` 失败是什么码？** `Adytum:AssertionFailed`。
- **为什么 `parse` 没有输出？** 通过了；检查退出码。
- **`lint` 与 `parse` 的区别？** lint 额外做文本级检查。
- **`--trace-errors` 在捕获的 try 里还有用吗？** 错误仍带栈信息。
- **怎么让 `fmt` 输出成？** `adytum fmt file.m` 直接改写（先备份）。

## 附录 H：错误相关函数速查

| 函数 | 用途 |
|---|---|
| `error` | 抛出错误（可带 identifier） |
| `warning` / `lastwarn` | 警告 |
| `assert` | 断言 |
| `MException` | 异常结构 |
| `rethrow` | 重新抛出 |
| `try/catch` | 捕获 |
| `exist` | 存在性检查 |
| `isvarname` | 变量名合法性 |
| `validateattributes`、`mustBe*` | 参数校验 |

## 附录 I：术语表

- **语法诊断（A 码）**：词法/语法阶段发现的问题，带偏移与位置。
- **运行时错误（`Adytum:*`）**：执行期抛出的错误。
- **E 码**：运行时错误的索引编号（`docs/errors.md` 的 E 表）。
- **span**：字节码指令与源偏移的映射。
- **trace**：调用栈的记录（`--trace-errors`）。
- **oracle**：自研语料 + 黄金值比对器（`adytum oracle`）。
- **golden gate**：黄金值一致性门禁（`scripts/golden_gate.py`）。
