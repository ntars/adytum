# 00 安装与首跑（中文）

本章覆盖 Adytum 的安装方式、首次运行、离线分发、包管理、编辑器集成、嵌入、
验证与排错。所有命令都可以在仓库根目录或安装前缀下直接复跑。

## 1. 环境要求

- 操作系统：macOS（ARM64 / x86_64）、Linux（x86_64 / aarch64）、Windows（x86_64）。
- 运行时：无外部依赖的单二进制 `adytum`（MIT 许可，纯 Rust 自研）。
- 磁盘：发布压缩包约 3–5 MB；源码构建需要 Rust 工具链与 1–2 GB 构建缓存。
- 网络：运行时**不发任何网络请求**；安装/升级需要时可手动下载发布资产。
- 许可：MIT；不含也不依赖 MathWorks 或 GNU Octave 的代码、文档、示例或字体。

## 2. 从 Release 安装（推荐）

### 2.1 install.sh

```sh
scripts/install.sh --from-release --version 1.0.0 --prefix ~/.local
```

脚本行为：

- 依 `uname -s`/`uname -m` 选择资产名：`adytum-Linux-X64`、`adytum-Linux-ARM64`、
  `adytum-macOS-ARM64`、`adytum-macOS-X64`、`adytum-Windows-X64`；
- 下载 `<asset>.tar.gz` 与 `SHA256SUMS`；
- 校验 SHA-256，不符直接失败；
- 解包到 `<prefix>/bin/adytum` 与 `<prefix>/share/adytum/stdlib/`；
- 若设置了 `ADYTUM_RELEASE_PUBKEY`，额外下载 `SHA256SUMS.sig` 并验签。

常用选项：

- `--prefix <dir>`：安装前缀（默认 `~/.local`）。
- `--version <ver>`：要安装的版本（纯数字，如 `1.0.0`）。
- `--base-url <url>`：自定义下载基址（本地镜像目录或 `file://` 均可）。
- `--no-build`：源码安装时跳过构建，复用 `target/release/adytum`。

### 2.2 adytumup（多版本管理）

```sh
scripts/adytumup.sh list-remote
scripts/adytumup.sh install 1.0.0 --prefix ~/.local/share/adytumup
scripts/adytumup.sh use 1.0.0    --prefix ~/.local/share/adytumup
scripts/adytumup.sh current      --prefix ~/.local/share/adytumup
```

目录布局：

- `<prefix>/versions/<ver>/`：解包后的版本目录；
- `<prefix>/current`：指向当前版本的软链；
- `<prefix>/current/bin/adytum`：便捷入口（等价于 `<ver>/adytum-<OS>-<ARCH>/adytum`）；
- `--base <dir|url>`：覆盖下载基址，支持本地镜像。

校验：

- 总会对照 `SHA256SUMS` 校验 tarball；
- 设置 `ADYTUM_RELEASE_PUBKEY` 时再验证 `SHA256SUMS.sig`。

## 3. 从源码构建

```sh
cargo build --release --locked -p adytum-cli
./target/release/adytum --version
```

或直接使用安装脚本（自动构建）：

```sh
scripts/install.sh --prefix ~/.local
scripts/install.sh --no-build --prefix ~/.local
```

- 需要 Rust 1.85+（workspace 的 `rust-version`）。
- 依赖白名单在 `deny.toml`；`cargo deny --offline check` 在 `make ci` 中运行。
- 一次性门禁：`make ci`（fmt-check → lint → test → deny → cleanroom → bench →
  bench-gate → capi-smoke）。
- 产物：`target/release/adytum`；WASM：`examples/wasm/pkg/`。

## 4. 离线包

```sh
scripts/build_offline.sh --out dist
tar tzf dist/adytum-offline-*.tar.gz | head
```

- 内容：`bin/adytum`、`share/adytum/stdlib/*.m`、`share/adytum/LICENSE`、
  `README.md`、`CHANGELOG.md`；
- 部署：拷到目标机器 → `tar xzf` → `<prefix>/bin/adytum --version`；
- 二进制会相对自身位置寻找 `share/adytum/stdlib`，无需环境变量。

## 5. 包管理器（pkg）

```sh
adytum pkg pack packages/plotx
adytum pkg publish --dry-run packages/plotx
adytum pkg install plotx-1.0.0.tgz --prefix /tmp/p
adytum pkg install plotx --from-index registry/index.json --prefix /tmp/p
adytum pkg list --prefix /tmp/p
adytum pkg info plotx --prefix /tmp/p
adytum pkg remove plotx --prefix /tmp/p
```

- 默认前缀：`$ADYTUM_PKG_DIR` → `$XDG_DATA_HOME/adytum/packages` →
  `~/.local/share/adytum/packages`。
- 包格式：`adytum.json`（name/version/description/deps）+ `+<namespace>/` 目录。
- 索引：`registry/index.json`（`scripts/pkg_index.py` 生成），schema
  `adytum.pkgindex/v1`。
- 锁文件：`adytum.lock`（`{"schema":"adytum.lock/v1","packages":{...}}`），
  记录 `version` 与 `sha256`；sha 不一致会拒绝安装。
- 版本约束：`>=1.0`、`<=2`、`>1`、`<2`、`=1.0.0`、`^1.2`（同主版本）。
- 依赖：`deps` 对照索引检查；不匹配报 `no matching version for <dep>`。
- 示例包：`csvx`、`plotx`、`statsx`、`linalgx`、`timex`、`sigx`。

## 6. 系统打包配方（packaging/）

- `packaging/homebrew/adytum.rb`：Homebrew formula；
- `packaging/scoop/adytum.json`：Scoop 清单；
- `packaging/winget/adytum.yaml`：winget 清单；
- `packaging/debian/control`：Debian 控制文件；
- `packaging/rpm/adytum.spec`：RPM spec；
- `Dockerfile`：基于 alpine 的镜像（下载 release tarball）。

校验：`python3 scripts/check_packaging.py`（6 files, 0 problems）。

## 7. 编辑器与语言服务器

```sh
adytum lsp    # JSON-RPC over stdio: diagnostics, hover, definition,
              # documentSymbol, rename, signatureHelp, completion, formatting
```

VS Code 扩展（`editors/vscode/`）：

```sh
cd editors/vscode
npm install && npx vsce package   # 若可联网安装 vsce
npm run package                   # 自带：scripts/package_vsix.py -> adytum-m-1.0.0.vsix
```

- 语法高亮 `syntaxes/adytum.tmLanguage.json`；
- 13 个代码片段 `snippets/adytum.json`；
- 命令 `Adytum: Run Current File`（`adytum run <file>`）；
- 配置项 `adytum.binary`（默认 `adytum`）。

## 8. 嵌入与 WASM

- C ABI：`include/adytum.h`、`libadytum` cdylib；冒烟 `make capi-smoke`。
- WASM REPL：`scripts/build_wasm.sh`、`scripts/wasm_smoke.sh`。
- 示例：`examples/embed/{c,python,rust}` 与 `examples/embed/run_all.sh`。
- FFI：`loadlibrary` / `calllib`（宿主平台，最多 4 个 f64 参数，f64 返回值）。

## 9. 验证安装

```sh
adytum --version            # adytum 1.0.0
adytum eval "disp(2+3)"     # 5
adytum oracle run --suite core --json
adytum bench --suite smoke --json
```

- `--version` 与 `Cargo.toml` 的 `workspace.package.version` 一致（当前 `1.0.0`）；
- `oracle run --suite core` → 全过；
- `bench --suite smoke` → 13/13（`jit_cases_passed` 7）。

## 10. 排错

- `adytum: command not found`：把 `<prefix>/bin` 加入 `PATH`。
- `stdlib` 找不到：确认 `<prefix>/share/adytum/stdlib` 或设置 `ADYTUM_PATH`。
- `ADYTUM_JIT=0` / `--jit off`：关闭 JIT，与 VM 结果一致。
- 安装校验失败：核对 `SHA256SUMS`；签名失败时确认公钥
  `docs/release-signing-key.pub`。
- 版本不一致：`git rev-parse 1.0.0^{commit}`；`release_check.sh --all`。
- 运行错误带 `file:line:col`；`adytum --trace-errors run file.m` 追加调用栈。

## 11. 版本与发布

- 版本真源：`Cargo.toml` 的 `workspace.package.version`（当前 `1.0.0`）。
- 语义化版本：修 bug 改修号、新功能改次号、不兼容改主号；tag 为纯数字。
- tag `1.0.0` → `588d070`；Release 含多平台 tarball、`SHA256SUMS`、
  `SHA256SUMS.sig`、`sbom.json`。
- 签名验签见 `docs/signing.md`；SBOM：`python3 scripts/sbom.py --out sbom.json`。

## 12. 目录结构速览

- `crates/`：17 个 Rust crate；
- `stdlib/`：`.m` 标准库（300+ 函数，含 `+containers/Map.m`）；
- `corpus/`：自研 Track T 语料与黄金值；
- `docs/`：手册、参考、兼容、错误码、ADR、RFC、威胁模型、签名；
- `examples/`：100 个示例 + `expected/`；
- `packages/`、`registry/`：示例包与索引；
- `scripts/`：门禁与工具；
- `fuzz/`：cargo-fuzz 三 target（parser / vm / formats）。

## 13. 快速自检清单

- [ ] `adytum --version` 输出 `adytum 1.0.0`
- [ ] `adytum eval "disp(2+3)"` 输出 `5`
- [ ] `adytum oracle run --suite core --json` 全过
- [ ] `adytum bench --suite smoke --json` 13/13
- [ ] `bash scripts/verify_claims.sh` → consistent
- [ ] `python3 scripts/golden_gate.py` → 0 problems
- [ ] `bash scripts/usability_gate.sh` → all checks passed
- [ ] `make ci` → exit 0

## 14. 环境变量

| 变量 | 作用 |
|---|---|
| `ADYTUM_JIT` | `0` 关闭 JIT；其它值/未设置则启用 |
| `ADYTUM_PATH` | 追加 `.m` 搜索路径（`:` 分隔） |
| `ADYTUM_PKG_DIR` | 包管理器前缀 |
| `ADYTUMUP_DIR` | adytumup 默认前缀 |
| `ADYTUM_LANG` | `zh` 开启中文帮助/诊断 |
| `ADYTUM_STDLIB` | 指定 stdlib 目录（LSP/工具使用） |
| `ADYTUM_RELEASE_PUBKEY` | 安装/升级时验证 `SHA256SUMS.sig` 的公钥路径 |
| `ADYTUM_SIGNING_KEY` | 发布者签名私钥路径 |
| `ADYTUM_GUI_SMOKE` | 保留（1.x 无 GUI） |

## 15. 命令行常用命令速查

```sh
adytum run file.m              # 运行脚本
adytum eval "disp(2+3)"        # 求值表达式
adytum repl                    # 交互 REPL
adytum parse file.m            # 语法检查
adytum check file.m            # 语法 + 语义检查
adytum fmt [--check] file.m    # 格式化
adytum lint file.m             # lint
adytum oracle run --suite core --json
adytum oracle record --suite builtins
adytum bench --suite smoke --json
adytum bench --suite perf --json
adytum bench --suite scale --json
adytum bench --suite big --json
adytum mat ls file.mat
adytum mlx extract file.mlx -o outdir
adytum formats inspect file.fig
adytum formats extract file.mlx -o dir
adytum formats render file.fig out.svg
adytum formats disasm file.p
adytum pkg install <dir|tgz|name> [--prefix <dir>] [--from-index <index.json>]
adytum pkg pack <dir> [--out f.tgz]
adytum pkg publish --dry-run <dir>
adytum pkg list|remove|info
adytum lsp
adytum --jit off ...
adytum --trace-errors run file.m
adytum --version
adytum help
```

## 16. 退出码与诊断

- `0` 成功；`1` 运行时/验证错误；`2` 用法错误；`3` 门禁失败。
- 运行错误带 `file:line:col`；函数内错误保留函数单元名与偏移。
- `--trace-errors` 追加 `at <function>` 调用栈。
- 诊断命令：`parse`（语法）、`check`、`lint`（语法 + 文本检查）、
  `oracle run --suite syntax-errors`（错误用例 7/7）。

## 17. 常见问题（安装相关）

1. **下载失败/无网络**：用 `--base-url` 指向本地镜像，或先手动下载。
2. **签名验证失败**：确认公钥与发布签名匹配（1.0.0 公钥见 `docs/release-signing-key.pub`）。
3. **`Permission denied`**：`chmod +x <prefix>/bin/adytum`。
4. **`stdlib` 找不到**：把 `stdlib/` 放到 `../share/adytum/stdlib` 或设 `ADYTUM_PATH`。
5. **`ADYTUM_JIT=0` 不一致**：按 `scripts/jit_consistency.sh` 报告处理。
6. **`adytum.lock sha256 mismatch`**：lock 与 tarball 不一致；删除该条目重装或换正确版本。
7. **`no matching version`**：`deps` 版本约束与索引不匹配；升级索引或放宽约束。
8. **Windows**：在 Git Bash / MSYS 中运行 `install.sh`，或用 WSL。

## 18. 卸载与升级

- 卸载：删 `<prefix>/bin/adytum` 与 `<prefix>/share/adytum/`；`adytumup` 删
  `<prefix>` 或对应 `versions/<ver>`；包用 `pkg remove`。
- 升级：`adytumup install <new>` + `use <new>`；或重跑 `install.sh --from-release`；
  对照 `CHANGELOG.md` 对应小节；重跑 §13 自检清单。
- 版本真源仍是 `Cargo.toml`；`release_check.sh` 校验 tag 与版本一致。

## 19. 与系统包管理器的关系

- `adytum` 不依赖系统包管理器；`packaging/` 用于把 release tarball 打包成系统包；
- 版本真源一致（`release_check.sh` 检查）。

## 20. 附录：关键路径速查

| 路径 | 内容 |
|---|---|
| `<prefix>/bin/adytum` | 可执行文件 |
| `<prefix>/share/adytum/stdlib/` | 标准库 `.m` 文件 |
| `$ADYTUM_PKG_DIR/index.json` | 已安装包索引 |
| `adytum.lock` | 当前目录的锁文件 |
| `registry/index.json` | 本地注册表索引 |
| `editors/vscode/adytum-m-1.0.0.vsix` | VS Code 扩展包 |
| `docs/site/index.html` | 静态文档站入口 |

## 21. 附录：安装失败自检顺序

1. 网络/镜像是否可达（`--base-url` 或本地目录）。
2. 资产名与平台是否匹配（`adytum-<OS>-<ARCH>.tar.gz`）。
3. `SHA256SUMS` 中是否存在该资产条目。
4. 校验和是否一致（不一致说明下载被截断/篡改）。
5. `.sig` 验签（若设置了 `ADYTUM_RELEASE_PUBKEY`）。
6. 解包目录与权限（`bin/` 可执行位）。
7. `adytum --version` 是否打印版本号。
8. 环境变量是否指向错误的 stdlib/pkg 目录。
