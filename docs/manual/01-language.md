# 01 语法与类型

- 语句、`%` 注释、`;` 抑制输出、`...` 续行。
- 数值：`double` 为主，另有 `single`、整数类型、`logical`、`complex`。
- 字符串：单引号 `char` 与双引号 `string` 两类；`class("abc")` → `string`。
- 容器：`cell`、`struct`、`struct` 数组（`s(1).a=1`）、`table`。
- 函数：`function`、匿名函数 `@(x) x.^2`、局部函数、嵌套函数。
- 类：`classdef`（值类/句柄类、继承、`properties`/`methods`、`events`、`enumeration`、`subsref`/`subsasgn`）。
- 控制流：`if/elseif/else/end`、`for`、`while`、`switch/case/otherwise`、`try/catch`、`break`/`continue`/`return`。
- 常见差异见 `docs/compat.md`。
