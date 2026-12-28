# 06 错误码与排错

- 语法错误：`adytum: file.m:行:列: syntax error at byte N: A203: unclosed '['`（中文：`...（未闭合的定界符）`）。
- 运行错误：`file.m:行:列: Adytum:UndefinedFunction: ...`；`help <name>` 查看可用函数。
- 诊断码表：A101 无效字符、A102 字符串未结束、A103 数字格式、A104 块注释、A201 意外记号、A202 缺少期望记号、A203 未闭合定界符、A204 缺少语句分隔符、A205 赋值目标无效、A206 缺少 end、A207 多余块结束符、A208 函数头无效、A209 switch 前置文本。
- 常见问题：
  - `UndefinedFunction`：`help name`；确认路径（`addpath`/`ADYTUM_PATH`）。
  - `DimensionsMismatch`：检查矩阵维度，用 `size`。
  - 打不开文件：检查 `Adytum:FileRead`/`FormatError` 消息里的路径与格式。
- 调试：`dbstack`、`adytum --trace-errors run file.m`（错误消息后附调用栈 `at <函数名>` 行）、`adytum parse file.m`、`adytum lint file.m`、`adytum fmt --check file.m`。
