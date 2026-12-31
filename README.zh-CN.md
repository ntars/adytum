# 洞渊 / Adytum

**Repository Description**: A self-developed .m runtime in Rust aligned with MATLAB's observable behavior (black-box target, not a clone): MIT, single binary, self-authored golden corpus — 1.0.0 preview, not production-ready | 自主研制的 Rust .m 运行时，以 MATLAB 外部行为为对标（黑盒对齐，非克隆/逆向）：MIT 许可、单一二进制、全自研语料与黄金值，1.0.0 预览版，未达生产可用

**Topics**: `cli` · `golden-corpus` · `interpreter` · `linear-algebra` · `matlab` · `matlab-alternative` · `mit-license` · `numerical-computing` · `runtime` · `rust` · `scientific-computing`

**用 Rust 自主研制的 `.m` 运行时，以 MATLAB 外部行为为对标：MIT 许可、单一二进制、全自研语料与黄金值。**

[English](./README.md) | **简体中文**

状态：`1.0.0` **预览版**（17 个 crate：词法/语法、字节码 VM、内置库、线性代数、可选 Cranelift JIT、Track T 语料、`.mat`/`.mlx`、C ABI、WASM REPL） · 维护：活跃 · 许可：MIT · **2026-12-30 独立行为复核：尚不能作为 `.m` 运行时直接替代使用，未达生产可用**（见 §2.1）。

---

## 1. 项目名称与定位

**洞渊（Adytum）** 是一个自包含的 `.m` 运行时——词法、语法、字节码 VM 与线性代数内核同在一个仓库、一个二进制里；不需要 MATLAB 许可，不链接 GPL 代码，不依赖 Python。

- 面向需要在没有 MATLAB 许可的情况下运行或嵌入 `.m` 代码的工程师。
- 采用 MIT 许可，可嵌入闭源宿主。
- 已实测的行为以 [docs/compat.md](./docs/compat.md) 为唯一记录；验收证据与已知缺陷见 [docs/acceptance.md](./docs/acceptance.md)。

**对标口径**：「对标 MATLAB」指**对外行为对齐**——语法与语义、函数签名/参数/返回值、错误与告警行为、数值容差、性能与体验；**不是克隆、重写或逆向 MATLAB**：不读、不抄、不反编译 MathWorks 源码或二进制，不调用 MATLAB 做测试对照，内部算法与数据结构自主选择；文件格式互操作（`.mat`、`.mlx`、`.fig`）按公开格式规范独立实现。本项目与 MathWorks 无关联、不受其背书。

## 2. 项目简介

`.m` 语言在工程与科研中广泛使用，但运行时闭源且绑定许可。洞渊把核心做小、做可审计：手写词法与语法分析器、字节码 VM、列主序数组，以及一条全自研黄金值测试线（Track T）——用例、预期结果与生成脚本全部在本仓库内原创完成（MIT），不使用任何外部对照运行时，不使用任何外部语料。

**适用场景**：求值 `.m` 脚本与函数、在 Rust 或 C 宿主中嵌入 `.m` 求值、自研语料黄金值回归验证。**不适用场景**：Simulink 模型、专有工具箱、图形界面应用构建器。

**优势**：全仓库 MIT；单一二进制；语料自研。**局限**：行为对齐只覆盖一部分，且已实现的函数中仍有错误或缩水实现（见 §2.1 与 `docs/compat.md`）；无 GUI 窗口、无 Simulink、无 GPU 硬件加速（仅 CPU 模拟，见 [ADR 0015](./docs/adr/0015-gpu-backend-1x-decision.md)）；黄金值是解析真值与自录输出的混合体——有闭式解的用例正在替换为解析/构造真值。

### 2.1 2026-12-30 独立行为复核

独立复核用 18 组黑盒探针跑了 release 构建（命令可复跑，记录在 `docs/acceptance.md`）。同一时间自动化门禁（`make ci`、695 条黄金、`scripts/usability_gate.sh`）全绿——门禁覆盖不到下列问题。

**结论：尚不能作为 `.m` 运行时直接替代使用；尚未达到 MATLAB 行为对齐；未达生产可用。**

| 领域 | 实测问题 |
| --- | --- |
| 一般矩阵 `eig` | 不收敛时静默回退接受错值，`roots`、`sqrtm` 继承误差；应显式报错 |
| 复数归约 | `sum`/`mean` 等不处理复数输入 |
| `fft` | 列向量输入返回行向量；非 2 的幂走 O(n²) 回退 |
| `table` | 构造语法为自定方言，与标准写法不一致；`readtable` 尺寸/属性不完整 |
| `containers.Map` | `isKey`/`keys`/`values` 被同名辅助函数遮蔽，调不到 Map 方法 |
| 优化/统计 | `fzero` 仅 2 参数；`fsolve` 差商粗糙；`linprog`/`quadprog`/`fmincon`/`anova1`/`anova2` 为简化算法或统计量错误 |
| 缺函数 | `optimset`、`optimoptions`、`set`/`get`、`text`/`line`/`fplot`、`textscan`、`system`、`lastwarn`、`isprop`、`getframe` 等 |
| 绘图导出 | PNG 无文字（标题/轴标/图例/刻度）；PDF 中文变 `?`；`imagesc` 不是热图；`LineStyle`/`LineWidth` 不生效 |
| 性能口径 | `bench` 测的是内部捕获路径（1e7 循环 ≈7 ms）；用户路径 `adytum run` 跑同一循环 ≈4 s |
| `parfor` | 仅顺序执行 |
| 面向对象 | handle 默认属性、部分继承与多输出方法错误或不支持 |

缺陷清单、验收判据与逐项修复卡记录在 `docs/acceptance.md` 与 `docs/compat.md`；每一项须黑盒探针转绿并有回归测试守护才算关闭。

## 3. 核心功能

| 功能 | 触发方式 | 结果 |
| --- | --- | --- |
| 版本与帮助契约 | `adytum --version`、`adytum --help` | 输出 `adytum <版本>` 与命令帮助；退出码 0 |
| 冒烟基准 | `adytum bench --suite smoke --json` | 单行 `adytum.bench/v1` JSON 报告（测试框架路径，不是用户路径性能） |
| 解析 `.m` | `adytum parse <file.m> [--json]` | 输出 `adytum.parse/v1` 报告与诊断（`A1xx`/`A2xx`） |
| 检查 `.m` | `adytum check <file.m>` | 只报解析诊断，不执行代码 |
| 求值 `.m` | `adytum run <file.m>` / `adytum eval "<code>"` / `adytum repl` | 在字节码 VM 上执行脚本与函数文件 |
| 黄金值套件 | `adytum oracle run --suite <core\|builtins\|linalg\|program\|sparse\|lang\|toolbox\|toolbox2\|io\|table\|formats\|plot\|gpu> --json` | Track T 与已提交的自研黄金值逐用例比对并报告一致性 |
| 格式 | `adytum formats inspect\|extract\|render\|disasm <file>` | 查看/提取/渲染 `.mat/.mlx/.fig/.slx/.p/.mlapp/.sldd` 容器 |
| 包管理 | `adytum pkg install\|list\|remove\|info ...` | 安装带 `+namespace` 函数的本地包 |
| 语言服务器 | `adytum lsp` | LSP（stdio JSON-RPC）：诊断与补全 |
| 格式化/检查 | `adytum fmt [--check] <file.m>`、`adytum lint <file.m>` | 空白规范化；解析诊断与警告 |

退出码：`0` 成功；`1` 运行时错误 / 尚未实现；`2` 用法错误；`3` 校验门禁未过。

## 4. 核心特性

| 特性 | 证据 |
| --- | --- |
| 单一二进制、零运行时依赖 | `cargo build --release` 产出 `target/release/adytum`；无 Python、JVM、MATLAB |
| 许可干净的嵌入 | MIT [LICENSE](./LICENSE)；`deny.toml` 拦截 copyleft 依赖 |
| 语义由黄金值套件守住 | Track T 比较值、class、size、报错行为与显示文本；有闭式解的用例要求解析真值 |
| 列主序值模型 | `adytum-core` 定义 `Dims` 与列主序 `NumericArray` |

## 5. 设计细节与工程取舍

- **先字节码 VM，后 JIT**（[ADR 0003](./docs/adr/0003-bytecode-vm-first.md)）：先到语义覆盖，可选的 Cranelift JIT 留作后续性能台阶。
- **列主序值**（[ADR 0004](./docs/adr/0004-column-major-values.md)）：列主序存储让 `size`/索引规则与线性代数内核自然贴合 `.m` 代码。
- **Rust**（[ADR 0001](./docs/adr/0001-rust.md)）：无 GC 的内存安全，并提供干净的 C ABI 供嵌入。
- **MIT**（[ADR 0002](./docs/adr/0002-mit-license.md)）：嵌入闭源宿主是目的，因此不链接 copyleft 源码。
- **语料全自研**：用例、黄金值、生成脚本与文档全部在本仓库内原创完成并采用 MIT；不使用任何外部语料、外部对照运行时或第三方测试套件做验收。
- **行为对标，不是克隆**：目标来自公开语言文档与数学定义；从不执行 MATLAB 作为对照。

## 6. 技术栈与依赖清单

| 层 | 选择 | 约束 |
| --- | --- | --- |
| 语言 | Rust | Edition 2024，MSRV 1.85（`Cargo.toml`） |
| 构建 | Cargo workspace，resolver 3 | `cargo build --release` |
| 检查与策略 | `rustfmt`、`clippy -D warnings`、`cargo-deny` | `Makefile`、`clippy.toml`、`deny.toml` |
| 运行时依赖 | `serde_json`（bench/CLI JSON） | 见 [THIRD-PARTY.md](./THIRD-PARTY.md) |
| 测试语料 | 自研 Track T（MIT） | 语料与黄金值在 `corpus/`；能取解析真值的新黄金必须用解析/构造真值 |

精确版本见 `Cargo.lock`；许可清单见 [THIRD-PARTY.md](./THIRD-PARTY.md)。

## 7. 安装与部署

环境要求：Rust 1.85+（stable）、`cargo`、`git`。不依赖系统库：`.mat` v7.3 使用纯 Rust 的 `hdf5-pure`。

```sh
git clone https://github.com/ntars/adytum.git
cd adytum
cargo build --release --locked
./target/release/adytum --version
```

预期输出：`adytum 1.0.0`。也可用安装脚本把二进制与标准库装到前缀目录（无需 root）：

```sh
bash scripts/install.sh --prefix "$HOME/.local"
"$HOME/.local/bin/adytum" --version
```

升级：`git pull && cargo build --release --locked`；卸载：`cargo clean` 并删除克隆目录。发布工作流会构建 Linux / macOS / Windows 产物，但**当前没有发布任何 git tag 或 GitHub Release**——请从源码构建。

## 8. 快速开始

```sh
cargo run --release -p adytum-cli -- bench --suite smoke --json
```

预期输出（单行 JSON，字段有删节）：

```text
{"schema":"adytum.bench/v1","suite":"smoke","cases":[{"name":"...","passed":true}],"metrics":[...]}
```

## 9. 配置说明

行为主要由命令行参数与 `ADYTUM_PATH`（附加路径搜索目录）决定；`--json` 切换为机器可读输出。未知参数以退出码 `2` 结束。

## 10. API 与模块说明

完整 API 参考见 [docs/api.md](./docs/api.md)，各 crate 的文档注释同步描述 CLI 与报告模式。

| crate | 职责 |
| --- | --- |
| `adytum-core` | `Dims`、列主序 `NumericArray`、共享 `AdytumError`、表格 |
| `adytum-syntax` | 词法、语法、AST、诊断（`A1xx`/`A2xx`） |
| `adytum-ir` | 降级与 VM 消费的中间表示 |
| `adytum-vm` | 字节码虚拟机与值模型 |
| `adytum-builtins` | 内置函数与常量 |
| `adytum-linalg` | 矩阵与线性代数内核 |
| `adytum-mat` / `adytum-mat73` | `.mat` v5/v6/v7 与 v7.3（HDF5）格式 |
| `adytum-mlx` / `adytum-formats` | `.mlx` 与容器格式检查 |
| `adytum-lsp` | 语言服务器 |
| `adytum-ffi` / `adytum-capi` | FFI 层与 C ABI（`libadytum`） |
| `adytum-jit` | 可选 Cranelift JIT |
| `adytum-wasm` | WASM REPL 绑定 |
| `adytum-bench` | 基准框架（`adytum.bench/v1`） |
| `adytum-cli` | `adytum` 二进制与集成测试 |

## 11. 目录结构

```text
crates/            17 个工作区 crate（core、syntax、ir、vm、builtins、linalg、mat、mat73、mlx、formats、lsp、ffi、jit、wasm、capi、bench、cli）
docs/              架构、API、兼容性、验收、命名、发布与 ADR
stdlib/            自研 `.m` 标准库与工具箱函数
bench/             基准框架说明与记录
corpus/            输入语料、用例与已提交黄金值
scripts/           门禁脚本（usability_gate.sh、verify_claims.sh、cleanroom_check.sh 等）
.github/           CI 工作流、Issue 与 PR 模板、CODEOWNERS
CHANGELOG.md       面向使用者的变更记录
```

## 12. 性能表现

2026-12-19 实测：`smoke` 套件通过 **13 / 13** 用例（这是正确性门禁，不是性能声明）。

基准口径提醒（2026-12-30 复核）：`adytum bench --suite perf --json` 的计时来自内部捕获路径，而不是执行用户脚本。同为 1e7 次标量循环，`adytum run script.m` 在 Apple Silicon release 构建上墙钟约 **4.0 s**，而 `bench` 报约 7 ms。`docs/usability.md` 中的数字只是捕获路径的回归基线，不能当作用户路径性能。

## 13. 安全与隐私

洞渊完全本地运行：不建立网络连接、不收集遥测、不上传文件。解析器与 VM 使用安全 Rust 编写（工作区设置 `unsafe_code = "forbid"`）。漏洞请按 [SECURITY.md](./SECURITY.md) 通过 GitHub Security Advisories 私下报告。

## 14. 兼容性说明

| 平台 | 状态 |
| --- | --- |
| Linux x86_64 / aarch64 | CI 构建并测试 |
| macOS x86_64 / aarch64 | CI 构建并测试 |
| Windows x86_64 | CI 构建并测试 |

不支持：32 位目标、大端目标、GPU、MATLAB 专有工具箱。对 `.m` 文件的行为对齐逐项记录在 [docs/compat.md](./docs/compat.md) 与 [docs/acceptance.md](./docs/acceptance.md)。

## 15. 已知问题与限制

- 当前为 **1.0.0 预览版**：求值、Track T、`.mat`/`.mlx`、C ABI 与 WASM 绑定已存在，但 2026-12-30 复核记录了阻断真实使用的缺陷（§2.1）：`eig`/`roots`/`sqrtm` 精度、复数归约、`fft` 形状与速度、`table` 语法、`containers.Map` 遮蔽、缺数学/绘图/工具函数、PNG/PDF 文字导出、`parfor` 仅顺序、`bench` 测错路径。
- 语法支持范围以 `CHANGELOG.md` 记录为准；未覆盖语法返回 `A1xx`/`A2xx` 诊断或以退出码 `1` 结束。
- 除 `docs/compat.md` 中列为已验证的行为外，不作一般性兼容声明。

## 16. 更新日志

见 [CHANGELOG.md](./CHANGELOG.md)。版本遵循语义化版本；标签不带 `v` 前缀。

## 17. 后续路线图

> 以下为计划项，不构成承诺。

| 里程碑 | 范围 | 状态 |
| --- | --- | --- |
| M1 | 词法/语法、`.m` 语法语料、`parse` 报告 | 已实现、门禁绿（行为缺陷见 `docs/acceptance.md`） |
| M2 | 值模型、字节码 VM、`run` / `eval` / `repl` | 已实现、门禁绿（行为缺陷在修） |
| M3 | 内置库与自研 Track T 黄金值套件 | 已实现、门禁绿（黄金值正在升级为解析真值） |
| M4 | 线性代数与数组内核 | 已实现、门禁绿（精度缺陷在修） |
| M5 | 写时复制内核、可选 Cranelift JIT、基准门禁 | 部分——JIT 只接在内部捕获路径上，`adytum run` 尚未使用 |
| M6+ | `.mat` v5/v6/v7.3、`.mlx`、C ABI、WASM REPL、classdef/string/table | 部分——覆盖面较广，行为缺陷未清 |
| 下一步 | 关闭 2026-12-30 复核缺陷清单：数值正确性、table/Map/字符串语义、中文绘图导出、用户路径性能、诚实的基准口径 | 进行中 |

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
- [docs/compat.md](./docs/compat.md) — 已实测行为记录
- [docs/acceptance.md](./docs/acceptance.md) — 验收证据与 2026-12-30 复核
- [docs/naming.md](./docs/naming.md) · [docs/release.md](./docs/release.md)
- [docs/usability.md](./docs/usability.md) — 可用性台账与验收检查
- [docs/provenance.md](./docs/provenance.md) — 起源与洁净室声明
- [docs/quickstart.md](./docs/quickstart.md) · [docs/manual/00-install.md](./docs/manual/00-install.md) — 快速上手与手册章节
- [docs/embedding.md](./docs/embedding.md) · [docs/packages.md](./docs/packages.md) — 嵌入（C、Python、Rust 和 `calllib`）与 `adytum pkg`
- [docs/formats-matrix.md](./docs/formats-matrix.md) · [docs/coverage-matrix.md](./docs/coverage-matrix.md) — 格式能力矩阵与函数覆盖
- [docs/testing.md](./docs/testing.md) · [docs/faq.md](./docs/faq.md) — 测试与覆盖率门禁、FAQ
- [CONTRIBUTING.md](./CONTRIBUTING.md) · [SECURITY.md](./SECURITY.md) · [CODE_OF_CONDUCT.md](./CODE_OF_CONDUCT.md)

### 2.1 更新（2026-12-31 R3 复核）

R3-01…R3-12 已关闭：datetime 数值构造与 datestr/datevec、table 行删除与 sortrows、复数 sort/unique、字符串与 sscanf/str2num/int2str/num2str、cell2mat 去 panic + panic 扫描、初等/特殊/线代补缺（hess/schur/eig(A,B)/N 维 permute/interp3）、图例配色/imagesc 刻度/polar/image/fill3/meshz、warning on/off/query、CLI help/doc 路径、eval 语句级 JIT（1e6 循环约 5 ms）与杂项函数。仍为 1.0.0 预览版；剩余限制见 docs/acceptance.md R3-13 与 docs/compat.md。
