# 洞渊 / Adytum

**Repository Description**: A self-developed MATLAB-compatible .m runtime in Rust for engineers: MIT, single binary, self-authored golden corpus | 自主研制的 Rust MATLAB 兼容运行时：运行 .m 文件、MIT 许可、单一二进制、全自研语料与黄金值

**Topics**: `cli` · `golden-corpus` · `interpreter` · `linear-algebra` · `matlab` · `matlab-compatible` · `mit-license` · `numerical-computing` · `runtime` · `rust` · `scientific-computing`

**用 Rust 自主研制的 MATLAB 兼容运行时：MIT 许可、单一二进制、全自研语料与黄金值。**

[English](./README.md) | **简体中文**

状态：`1.0.1`（M0–M6：解析器、字节码 VM、内置库、线性代数、Cranelift JIT、Track T 自研黄金值语料、`.mat`/`.mlx`、C ABI、WASM REPL） · 维护：活跃 · 许可：MIT

---

## 1. 项目名称与定位

**洞渊（Adytum）** 是一个自包含的 `.m` 运行时——词法、语法、字节码 VM 与线性代数内核同在一个仓库、一个二进制里；不需要 MATLAB 许可，不链接 GPL 代码，不依赖 Python。

- 面向需要在没有 MATLAB 许可的情况下运行或嵌入 `.m` 代码的工程师。
- 采用 MIT 许可，可嵌入闭源宿主。
- 当前已实测的兼容项以 [docs/compat.md](./docs/compat.md) 为唯一记录。

## 2. 项目简介

MATLAB 语言在工程与科研中广泛使用，但运行时闭源且绑定许可；现有开源运行时有 copyleft 或嵌入能力不足。洞渊把核心做小、做可审计：手写词法与语法分析器、字节码 VM、列主序并按 MATLAB 类型规则处理的数组，以及一条全自研黄金值测试线（Track T）——用例、预期结果与生成脚本全部在本仓库内原创完成（MIT），不使用任何外部对照运行时或第三方语料。

**适用场景**：运行 `.m` 脚本、在 Rust 或 C 宿主中嵌入 `.m` 求值、自研语料黄金值回归验证。**不适用场景**：Simulink 模型执行、专有工具箱、图形界面应用。

**优势**：全仓库 MIT；单一二进制；语料与黄金值 100% 自研。**局限**：MATLAB 兼容面见 `docs/compat.md`；无 GUI、无 Simulink、无 GPU 硬件加速（仅 CPU 模拟，见 ADR 0015）。可用 `adytum oracle run --suite core --json` 对照已提交的自研 golden 检查语义。

## 3. 核心功能

| 功能 | 触发方式 | 结果 |
| --- | --- | --- |
| 版本与帮助契约 | `adytum --version`、`adytum --help` | 输出 `adytum <版本>` 与命令帮助；退出码 0 |
| 冒烟基准 | `adytum bench --suite smoke --json` | 单行 `adytum.bench/v1` JSON 报告，含机器信息与用例结果 |
| 解析 `.m` | `adytum parse <file.m> [--json]` | 输出 `adytum.parse/v1` 报告与诊断（`A1xx`/`A2xx`） |
| 检查 `.m` | `adytum check <file.m>` | 只报解析诊断，不执行代码 |
| 求值 `.m`（M2） | `adytum run <file.m>` / `adytum eval "<code>"` | 计划中；M2 前返回 `not yet available`，退出码 1 |
| 自研黄金值套件（M3） | `adytum oracle run --suite <name> --json` | 已完成；Track T 与自研 golden 逐用例比对并报告一致性 |

退出码：`0` 成功；`1` 运行时错误 / 尚未实现；`2` 用法错误；`3` 校验门禁未过。

## 4. 核心特性

| 特性 | 证据 |
| --- | --- |
| 单一二进制、零运行时依赖 | `cargo build --release` 产出 `target/release/adytum`；无 Python、JVM、MATLAB |
| 许可干净的嵌入 | MIT [LICENSE](./LICENSE)；`deny.toml` 拦截 copyleft 依赖 |
| 语义由自研黄金值钉死 | Track T 用例比较值、class、size、报错行为与显示文本，对照自研 golden |
| 列主序值模型 | `adytum-core` 定义 `Dims` 与列主序 `NumericArray` |

## 5. 设计细节与工程取舍

- **先字节码 VM，后 JIT**（[ADR 0003](./docs/adr/0003-bytecode-vm-first.md)）：先到语义覆盖，可选的 Cranelift JIT 留作后续性能台阶。
- **列主序值**（[ADR 0004](./docs/adr/0004-column-major-values.md)）：对齐 MATLAB 内存布局，`size` 与索引规则自然一致。
- **Rust**（[ADR 0001](./docs/adr/0001-rust.md)）：无 GC 的内存安全，并提供干净的 C ABI 供嵌入。
- **MIT**（[ADR 0002](./docs/adr/0002-mit-license.md)）：嵌入闭源宿主是目的，因此不链接 copyleft 源码。
- **语料 100% 自研（自研语料）**：用例、黄金值、生成与校验脚本全部在本仓库原创完成并采用 MIT；不引入任何外部语料、对照运行时或第三方测试套件。

## 6. 技术栈与依赖清单

| 层 | 选择 | 约束 |
| --- | --- | --- |
| 语言 | Rust | Edition 2024，MSRV 1.85（`Cargo.toml`） |
| 构建 | Cargo workspace，resolver 3 | `cargo build --release` |
| 检查与策略 | `rustfmt`、`clippy -D warnings`、`cargo-deny` | `Makefile`、`clippy.toml`、`deny.toml` |
| 运行时依赖 | `serde_json`（bench/CLI JSON） | 见 [THIRD-PARTY.md](./THIRD-PARTY.md) |
| 测试语料 | 自研 Track T（MIT） | 由 `adytum oracle record` 在仓库内自产 |

精确版本见 `Cargo.lock`；许可清单见 [THIRD-PARTY.md](./THIRD-PARTY.md)。

## 7. 安装与部署

环境要求：Rust 1.85+（stable）、`cargo`、`git`。不依赖系统库：`.mat` v7.3 使用纯 Rust 的 `hdf5-pure`。

```sh
git clone https://github.com/ntars/adytum.git
cd adytum
cargo build --release --locked
./target/release/adytum --version
```

预期输出：`adytum 1.0.1`。也可用安装脚本把二进制与标准库装到前缀目录（无需 root）：

```sh
bash scripts/install.sh --prefix "$HOME/.local"
"$HOME/.local/bin/adytum" --version
```

升级：`git pull && cargo build --release --locked`；卸载：`cargo clean` 并删除克隆目录。每个 [GitHub Release](https://github.com/ntars/adytum/releases) 附带 Linux / macOS / Windows 预编译包。

## 8. 快速开始

```sh
cargo run --release -p adytum-cli -- bench --suite smoke --json
```

预期输出（单行 JSON，字段有删节）：

```text
{"schema":"adytum.bench/v1","suite":"smoke","cases":[{"name":"...","passed":true}],"metrics":[...]}
```

## 9. 配置说明

行为主要由命令行参数决定，`--json` 切换为机器可读输出；`ADYTUM_CORPUS` 可指定 oracle 语料目录。未知参数以退出码 `2` 结束。

## 10. API 与模块说明

完整 API 参考见 [docs/api.md](./docs/api.md)，各 crate 的文档注释同步描述 CLI 与报告模式。

| crate | 职责 |
| --- | --- |
| `adytum-core` | `Dims`、列主序 `NumericArray`、共享 `AdytumError` |
| `adytum-syntax` | 词法、语法、AST、诊断（`A1xx`/`A2xx`） |
| `adytum-ir` | VM 消费的中间表示 |
| `adytum-vm` | 字节码虚拟机与值模型 |
| `adytum-builtins` | 内置函数与常量 |
| `adytum-linalg` | 矩阵与线性代数内核 |
| `adytum-bench` | 基准框架（`adytum.bench/v1`） |
| `adytum-cli` | `adytum` 二进制与集成测试 |

## 11. 目录结构

```text
crates/            第 10 节列出的八个工作区 crate
docs/              架构、API、兼容性、命名、发布与 ADR
bench/             基准框架说明与记录
corpus/            输入语料清单与哈希
.github/           CI 工作流、Issue 与 PR 模板、CODEOWNERS
CHANGELOG.md       面向使用者的变更记录
```

## 12. 性能表现

2026-12-19 实测（`bench/README.md`）：`smoke` 套件通过 **13 / 13** 用例。这是正确性门禁，不是性能声明；延迟与吞吐数字会随里程碑记入 `bench/README.md` 并附机器信息。

## 13. 安全与隐私

洞渊完全本地运行：不建立网络连接、不收集遥测、不上传文件。解析器与 VM 使用安全 Rust 编写（工作区设置 `unsafe_code = "forbid"`）。漏洞请按 [SECURITY.md](./SECURITY.md) 通过 GitHub Security Advisories 私下报告。

## 14. 兼容性说明

| 平台 | 状态 |
| --- | --- |
| Linux x86_64 / aarch64 | CI 构建并测试 |
| macOS x86_64 / aarch64 | CI 构建并测试 |
| Windows x86_64 | CI 构建并测试 |

不支持：32 位目标、大端目标、GPU、MATLAB 专有工具箱。对 `.m` 文件的运行兼容性逐项记录在 [docs/compat.md](./docs/compat.md)。

## 15. 已知问题与限制

- 当前状态为 **1.0.1**：求值（`run`/`eval`/`repl`）、Track T oracle 套件、`.mat`/`.mlx`、C ABI 与 WASM REPL 均已实现。
- 语法支持范围以 `CHANGELOG.md` 记录为准；未覆盖语法返回 `A1xx`/`A2xx` 诊断或以退出码 `1` 结束。
- 除 `docs/compat.md` 列出的用例外，不声称与任何外部语言实现兼容。

## 16. 更新日志

见 [CHANGELOG.md](./CHANGELOG.md)。版本遵循语义化版本；标签不带 `v` 前缀；`1.0.0-alpha.2` 这类预发布标签使用附注标签。

## 17. 后续路线图

> 以下为计划项，不构成承诺。

| 里程碑 | 范围 | 状态 |
| --- | --- | --- |
| M1 | 词法/语法、`.m` 语法语料、`parse` 报告 | 推进中 |
| M2 | 值模型、字节码 VM、`run` / `eval` / `repl` | 计划 |
| M3 | 内置库与自研 Track T 黄金值套件 | 已完成 |
| M4 | 线性代数与数组内核 | 计划 |
| M5 | 写时复制内核、可选 Cranelift JIT、基准门禁 | 计划 |

## 18. 参与贡献

开发环境搭建、分支模型、提交规范（Conventional Commits）与 PR 要求见 [CONTRIBUTING.md](./CONTRIBUTING.md)；社区行为准则见 [CODE_OF_CONDUCT.md](./CODE_OF_CONDUCT.md)；Issue 使用 `.github/ISSUE_TEMPLATE/` 下的模板。

## 19. 版权与许可

Copyright © 2026 Adytum contributors。采用 MIT 许可（SPDX：`MIT`），全文见 [LICENSE](./LICENSE)。本项目与 MathWorks 无关联，也不受其背书。

## 20. THIRD-PARTY.md 合规声明

第三方依赖与许可见 [THIRD-PARTY.md](./THIRD-PARTY.md)；语料来源声明见 [corpus/sources.json](./corpus/sources.json)；洁净室/起源声明见 [docs/provenance.md](./docs/provenance.md)（由 `scripts/cleanroom_check.sh` 执行）。

## 相关文件

- [README.md](./README.md) — 英文版
- [docs/architecture.md](./docs/architecture.md) — 架构与 crate 边界
- [docs/api.md](./docs/api.md) — API 与 CLI 参考
- [docs/compat.md](./docs/compat.md) — 已实测兼容记录
- [docs/naming.md](./docs/naming.md) · [docs/release.md](./docs/release.md)
- [docs/usability.md](./docs/usability.md) — 可用性台账与验收检查
- [docs/provenance.md](./docs/provenance.md) — 起源与洁净室声明
- [docs/quickstart.md](./docs/quickstart.md) · [docs/manual/00-install.md](./docs/manual/00-install.md) — 快速上手与手册章节
- [docs/embedding.md](./docs/embedding.md) · [docs/packages.md](./docs/packages.md) — 嵌入（C、Python、Rust 和 `calllib`）与 `adytum pkg`
- [docs/formats-matrix.md](./docs/formats-matrix.md) · [docs/coverage-matrix.md](./docs/coverage-matrix.md) — 格式能力矩阵与 500 函数覆盖
- [docs/testing.md](./docs/testing.md) · [docs/faq.md](./docs/faq.md) — 测试与覆盖率门禁、FAQ
- [CONTRIBUTING.md](./CONTRIBUTING.md) · [SECURITY.md](./SECURITY.md) · [CODE_OF_CONDUCT.md](./CODE_OF_CONDUCT.md)
