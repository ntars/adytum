# 洞渊 / Adytum

**Repository Description**: A MATLAB-compatible .m runtime in Rust for engineers: MIT, single binary, differential-tested against Octave | 给工程师的 Rust MATLAB 兼容运行时：运行 .m 文件、MIT 许可、单一二进制、与 Octave 逐值对拍

**Topics**: `cli` · `differential-testing` · `interpreter` · `linear-algebra` · `matlab` · `matlab-compatible` · `mit-license` · `numerical-computing` · `octave` · `runtime` · `rust` · `scientific-computing`

**用 Rust 写的 MATLAB 兼容运行时：MIT 许可、单一二进制、与 Octave 逐值对拍。**

洞渊（Adytum）是一个自包含的 `.m` 运行时——词法、语法、字节码 VM 与线性代数
内核同在一个仓库、一个二进制里；不需要 MATLAB 许可，不链接 GPL 代码，不依赖
Python。MIT 许可允许闭源宿主嵌入。

> 当前状态：`1.0.0-alpha.1`（M0 骨架）。语言能力按里程碑逐步落地，已通过
> 实测的兼容项见 [docs/compat.md](docs/compat.md)。

## 快速开始

```sh
cargo build --release
target/release/adytum --version
target/release/adytum bench --suite smoke --json
```

## 命令

| 命令 | 里程碑 | 用途 |
|---|---|---|
| `adytum --version` | M0 | 输出 `adytum <版本>` |
| `adytum bench --suite smoke --json` | M0 | 输出单行 `adytum.bench/v1` 报告 |
| `adytum parse <file.m> --json` | M1 | 解析 `.m` 并报告诊断 |
| `adytum run <file.m>` / `adytum eval "<code>"` | M2 | 求值 `.m` 代码 |
| `adytum repl` | M2 | 交互式会话 |
| `adytum oracle run --suite <name> --json` | M3 | Track T 差分套件 |

退出码：`0` 成功；`1` 运行时错误 / 尚未实现；`2` 用法错误；`3` 校验门禁未过。

## 分数表

2026-12-19 实测（见 [bench/README.md](bench/README.md)）：

| 套件 | 通过 / 总数 | 通过率 | 用时 |
|---|---|---|---|
| `smoke` | 6 / 6 | 1.000 | 见 bench/README.md |

## 一句话设计

值模型是列主序数组，class 规则对齐 MATLAB（`double`、`logical`、`char`、
`cell`、`struct`、函数句柄）。语义由 Track T 钉死：每个语义点写自包含的 `.m`
用例，在本机 GNU Octave（外部 oracle，不链接进产品）与 Adytum 上各跑一次，
比较值、class、size、是否报错和显示文本。性能按阶梯推进：字节码 VM →
写时复制数组内核 → 可选 Cranelift JIT。

## 许可

MIT——见 [LICENSE](LICENSE) 与 [THIRD-PARTY.md](THIRD-PARTY.md)。
本项目与 MathWorks 无关联，也不受其背书。
