# Error code dictionary

Generated from `crates/adytum-syntax/src/diagnostic.rs` and the `Adytum:*` identifiers in `crates/` and `stdlib/`.

## Syntax diagnostics (A-codes)

| Code | Meaning (EN) | 中文提示 |
|---|---|---|
| `A101` | invalid character | 无效字符 |
| `A102` | unterminated string literal | 字符串字面量未结束 |
| `A103` | malformed numeric literal | 数字字面量格式错误 |
| `A104` | unterminated block comment | 块注释未结束 |
| `A201` | unexpected token | 意外的记号 |
| `A202` | expected token/construct | 缺少期望的记号或结构 |
| `A203` | unclosed delimiter | 未闭合的定界符 |
| `A204` | missing statement separator | 缺少语句分隔符 |
| `A205` | invalid assignment target | 赋值目标无效 |
| `A206` | block missing its end | 代码块缺少 end |
| `A207` | stray block terminator | 多余的块结束符 |
| `A208` | invalid function header | 函数头无效 |
| `A209` | text before first case in switch | switch 中 case 之前有文本 |

## Runtime identifiers

| Identifier | 含义 | 修法提示 |
|---|---|---|
| `Adytum:AccessViolation` | 访问权限违规 | 检查属性/方法的访问修饰符 |
| `Adytum:ClassNotFound` | 继承的父类文件不在搜索路径（superclass/obj@Parent） | 把父类 `.m` 放到当前目录或 addpath 路径（错误列出搜索路径） |
| `Adytum:ClassCycle` | 类继承成环（A<B<A 或自继承） | 检查 `classdef` 的 `<` 父类链 |
| `Adytum:AbstractClass` | 实例化抽象类或存在未实现的抽象方法 | 实现所有 `methods (Abstract)` 方法或使用具体子类 |
| `Adytum:SealedClass` | 继承 `classdef (Sealed)` 类 | 移除继承或去掉父类 `Sealed` 属性 |
| `Adytum:AssertionFailed` | 断言失败 | 检查 assert 条件 |
| `Adytum:AssignmentSize` | 赋值大小不匹配 | 检查左右两侧元素数 |
| `Adytum:BenchFailed` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:BenchSerialize` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:CellConstruction` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:CellIndex` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:CallbackError` | 显式 onCleanup/timer 回调执行失败（消息保留原 identifier/message） | 检查回调函数与输入并捕获错误 |
| `Adytum:CleanupError` | 自动清理（函数返回/clear）期间 delete 回调失败，转为 warning | 查看 warning 文本与回调实现 |
| `Adytum:CholeskyNotPD` | 矩阵非正定 | chol 需要正定矩阵 |
| `Adytum:ComplexOrdering` | 复数不可排序 | 对 abs 或 real 排序 |
| `Adytum:CorpusManifest` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:DimensionMismatch` | 数组维度不匹配 | 用 size 检查维度 |
| `Adytum:DimensionsMismatch` | 矩阵维度不匹配 | 用 size 检查维度 |
| `Adytum:EndOutsideIndex` | end 出现在索引之外 | 仅可在索引表达式中使用 end |
| `Adytum:Fatal` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:FileNotFound` | 文件不存在 | 检查路径 |
| `Adytum:FileOpen` | 文件打开失败 | 检查权限/路径 |
| `Adytum:FileRead` | 文件读取失败 | 检查路径与权限 |
| `Adytum:FileWrite` | 文件写入失败 | 检查路径与权限 |
| `Adytum:FormatError` | 文件格式错误 | 用 adytum formats inspect 检查文件 |
| `Adytum:IndexMask` | 索引掩码无效 | 逻辑掩码长度需匹配 |
| `Adytum:IndexOutOfBounds` | 索引越界 | 检查下标范围与 end |
| `Adytum:InternalError` | 内部 panic 被拦截 | 上报复现输入；退出码 1 |
| `Adytum:Internal` | 内部错误 | 提交 issue 并提供复现 |
| `Adytum:InvalidOperation` | timer 状态非法（已删除或已在运行） | 先检查 Running/删除状态再 start |
| `Adytum:InvalidArgument` | 参数无效 | 检查参数类型/取值 |
| `Adytum:InvalidAssignment` | 赋值无效 | 检查左值 |
| `Adytum:InvalidCall` | 调用形式无效 | 检查参数个数与用法 |
| `Adytum:InvalidDate` | 日期字符串无效 | datetime 需要 YYYY-MM-DD 等格式 |
| `Adytum:InvalidField` | 字段名无效 | 检查字段名 |
| `Adytum:InvalidFileId` | 无效文件句柄 | fopen 是否成功、是否已 fclose |
| `Adytum:InvalidIndex` | 索引无效 | 检查索引表达式 |
| `Adytum:InvalidJSON` | JSON 解析失败 | 检查 JSON 文本 |
| `Adytum:InvalidOperand` | 运算符不支持该操作数 | 检查类型与比较运算 |
| `Adytum:InvalidParameterName` | 名值参数名无效 | 检查 arguments 声明 |
| `Adytum:InvalidWorkspace` | 工作区无效 | 检查变量名 |
| `Adytum:Io` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:Jit` | JIT 编译错误 | 用 --jit off 回退 VM 对比 |
| `Adytum:NumericalFailure` | 数值算法未收敛/残差超限（eig QR、sqrtm 等） | 检查输入/放宽预算（排查 NaN/Inf），见 RT-01 |
| `Adytum:Mat` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:MatFormat` | MAT 格式错误 | 确认是 v5/v6/v7 或 v7.3 |
| `Adytum:MatIo` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:MatUnsupported` | MAT 不支持的存储类型 | 函数句柄/对象不能存入 .mat |
| `Adytum:MaxRecursion` | 递归过深 | 检查递归终止条件 |
| `Adytum:Mlx` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:NonExistentField` | 字段不存在 | 用 fieldnames 查看 |
| `Adytum:NotEnoughInputs` | 输入参数不足 | 检查函数签名 |
| `Adytum:NotEnoughOutputs` | 输出参数不足 | 检查调用形式 |
| `Adytum:OracleCase` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:OracleGolden` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:OracleIo` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:OracleMissingSuite` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:RankDeficient` | 矩阵秩亏 | 检查线性方程组 |
| `Adytum:ReshapeError` | reshape 元素数不匹配 | 检查维度乘积 |
| `Adytum:Runtime` | 通用运行时错误（网络/文件下载、XML/文本读写等） | 读取消息中的 detail；检查 URL/路径、协议、大小与超时限制 |
| `Adytum:SingularMatrix` | 矩阵奇异 | 检查可逆性/条件数 |
| `Adytum:StepLimit` | 执行步数超限 | 检查循环终止条件 |
| `Adytum:TableDimensionMismatch` | 表列长度不一致 | 检查各列行数 |
| `Adytum:TableParseError` | CSV/表格解析错误 | 检查文件字段数与引号 |
| `Adytum:TableDuplicateName` | table 变量重名 | 变量名须唯一（`from_columns` 校验） |
| `Adytum:InvalidTableVariableName` | table 变量名非法（空/首字符/字符集/超 63 字符/保留字） | 改用合法标识符 |
| `Adytum:InvalidRowNames` | RowNames 长度与行数不符或重复/空串 | 提供 nrows 个唯一非空名字 |
| `Adytum:InvalidTableArgument` | table 构造参数不合法（名字与列数不符、无变量仅有选项等） | 检查 table(...) 参数 |
| `Adytum:fzero` | fzero 找不到变号区间（区间端点同号或标量猜测扩展 40 次失败），具体 id 为 `Adytum:fzero:NoBracket` | 给 [a b] 区间或换初值 |
| `Adytum:fsolve` | fsolve 未收敛（warning，id `Adytum:fsolve:NotConverged`），exitflag=0 | 检查初值/迭代上限 |
| `Adytum:fminsearch` | fminsearch 未收敛（warning，id `Adytum:fminsearch:NotConverged`），exitflag=0 | 检查初值/迭代上限 |
| `Adytum:NoCJKFont` | 找不到系统 CJK 字体或缺少字形（warning，仅打印一次），图中画占位框 `□` | 安装系统 CJK 字体或设置 `ADYTUM_FONT_PATH` |
| `Adytum:InvalidProperty` | 绘图属性/格式串未知（如 `plot(x,y,'Bogus')`） | 使用 LineWidth/Color/LineStyle/Marker/MarkerSize 或格式串 |
| `Adytum:linprog` | linprog 解违反约束（具体 id `Adytum:linprog:ConstraintViolation`：不等式/等式/边界超出 1e-8） | 检查约束或报告数值问题 |
| `Adytum:anova1` | anova1 无残差自由度（dfW<=0，具体 id `Adytum:anova1:NoResidual`） | 每组至少 2 个观测或增加组数 |
| `Adytum:anova2` | anova2 无残差自由度（dfe<=0，具体 id `Adytum:anova2:NoResidual`） | 至少 2 行 2 列 |
| `Adytum:TooManyInputs` | 输入参数过多 | 检查函数签名 |
| `Adytum:TooManyOutputs` | 输出参数过多 | 检查调用形式 |
| `Adytum:UnassignedOutput` | 输出未赋值 | 检查函数输出变量 |
| `Adytum:UnboundResult` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:UndefinedFunction` | 未定义函数或变量 | 用 help <name> 确认函数；检查拼写与路径 |
| `Adytum:UndefinedMethod` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:UndefinedVariable` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:UnknownSuite` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:UnknownTableVariable` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:UnrecognizedEvent` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:SystemError` | 系统命令执行失败 | 检查命令与 shell 可用性 |
| `Adytum:UniformOutput` | cellfun/arrayfun 默认 UniformOutput=true 时输出不是标量或无法拼接 | 改用 'UniformOutput', false 返回 cell，或让函数返回标量 |
| `Adytum:Unsupported` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:X` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:Xlsx` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:stringConcat` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:Dictionary` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:Error` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:FfiError` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:ImageFormat` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:MapUnsupported` | 运行时错误 | 读取错误消息中的 detail |
| `Adytum:Mat73` | 运行时错误 | 读取错误消息中的 detail |

CLI helpers: `adytum --trace-errors run file.m` appends `at <function>` call-stack lines to runtime errors; `adytum lint` / `adytum fmt --check` / `adytum parse` inspect files.

Total codes: 13 syntax + 68 runtime = 81

## Runtime error codes (E-codes)

| Code | Identifier | 含义 | 修法提示 |
|---|---|---|---|
| `E101` | `Adytum:AccessViolation` | 访问权限违规 | 检查属性/方法的访问修饰符 |
| `E102` | `Adytum:AssertionFailed` | 断言失败 | 检查 assert 条件 |
| `E103` | `Adytum:AssignmentSize` | 赋值大小不匹配 | 检查左右两侧元素数 |
| `E104` | `Adytum:BenchFailed` | 运行时错误 | 读取错误消息中的 detail |
| `E105` | `Adytum:BenchSerialize` | 运行时错误 | 读取错误消息中的 detail |
| `E106` | `Adytum:CellConstruction` | 运行时错误 | 读取错误消息中的 detail |
| `E107` | `Adytum:CellIndex` | 运行时错误 | 读取错误消息中的 detail |
| `E108` | `Adytum:CholeskyNotPD` | 矩阵非正定 | chol 需要正定矩阵 |
| `E109` | `Adytum:ComplexOrdering` | 复数不可排序 | 对 abs 或 real 排序 |
| `E110` | `Adytum:CorpusManifest` | 运行时错误 | 读取错误消息中的 detail |
| `E111` | `Adytum:DimensionMismatch` | 数组维度不匹配 | 用 size 检查维度 |
| `E112` | `Adytum:DimensionsMismatch` | 矩阵维度不匹配 | 用 size 检查维度 |
| `E113` | `Adytum:EndOutsideIndex` | end 出现在索引之外 | 仅可在索引表达式中使用 end |
| `E114` | `Adytum:Fatal` | 运行时错误 | 读取错误消息中的 detail |
| `E115` | `Adytum:FileNotFound` | 文件不存在 | 检查路径 |
| `E116` | `Adytum:FileOpen` | 文件打开失败 | 检查权限/路径 |
| `E117` | `Adytum:FileRead` | 文件读取失败 | 检查路径与权限 |
| `E118` | `Adytum:FileWrite` | 文件写入失败 | 检查路径与权限 |
| `E119` | `Adytum:FormatError` | 文件格式错误 | 用 adytum formats inspect 检查文件 |
| `E120` | `Adytum:IndexMask` | 索引掩码无效 | 逻辑掩码长度需匹配 |
| `E121` | `Adytum:IndexOutOfBounds` | 索引越界 | 检查下标范围与 end |
| `E122` | `Adytum:Internal` | 内部错误 | 提交 issue 并提供复现 |
| `E123` | `Adytum:InvalidArgument` | 参数无效 | 检查参数类型/取值 |
| `E124` | `Adytum:InvalidAssignment` | 赋值无效 | 检查左值 |
| `E125` | `Adytum:InvalidCall` | 调用形式无效 | 检查参数个数与用法 |
| `E126` | `Adytum:InvalidDate` | 日期字符串无效 | datetime 需要 YYYY-MM-DD 等格式 |
| `E127` | `Adytum:InvalidField` | 字段名无效 | 检查字段名 |
| `E128` | `Adytum:InvalidFileId` | 无效文件句柄 | fopen 是否成功、是否已 fclose |
| `E129` | `Adytum:InvalidIndex` | 索引无效 | 检查索引表达式 |
| `E130` | `Adytum:InvalidJSON` | JSON 解析失败 | 检查 JSON 文本 |
| `E131` | `Adytum:AbstractClass` | 抽象类不可实例化 | 实现所有抽象方法 |
| `E132` | `Adytum:SealedClass` | 继承 sealed 类 | 移除继承关系 |
