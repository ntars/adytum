# 00 安装与首跑

本章覆盖 Adytum 的安装方式、首次运行、离线分发、包管理、编辑器集成、嵌入、
验证与排错。所有命令都在仓库根目录或安装后的前缀下可复跑。

## 1. 环境要求

- 操作系统：macOS（ARM64 / x86_64）、Linux（x86_64 / aarch64）、Windows（x86_64）。
- 运行时：无外部依赖的单二进制 `adytum`（MIT 许可，纯 Rust 自研）。
- 磁盘：发布压缩包约 3–5 MB；源码构建需要 Rust 工具链与约 1–2 GB 构建缓存。
- 网络：运行时**不发任何网络请求**；安装/升级需要下载发布资产时可以手动下载。
- 许可证：MIT；不包含也不依赖 MathWorks 或 GNU Octave 的任何代码、文档、示例或字体。

## 2. 从 Release 安装（推荐）

### 2.1 install.sh

```sh
scripts/install.sh --from-release --version 1.0.0 --prefix ~/.local
```

脚本行为：

- 根据 `uname -s` / `uname -m` 选择资产名：`adytum-Linux-X64`、`adytum-Linux-ARM64`、
  `adytum-macOS-ARM64`、`adytum-macOS-X64`、`adytum-Windows-X64`；
- 下载 `<asset>.tar.gz` 与 `SHA256SUMS`；
- 校验 SHA-256，不匹配直接失败退出；
- 解包到 `<prefix>/bin/adytum` 与 `<prefix>/share/adytum/stdlib/`；
- 若设置了 `ADYTUM_RELEASE_PUBKEY`，额外下载 `SHA256SUMS.sig` 并用
  `scripts/verify_signature.sh` 验签（Ed25519 或 RSA/ECDSA）。

常用选项：

- `--prefix <dir>`：安装前缀（默认 `~/.local`）。
- `--version <ver>`：要安装的版本号（纯数字，如 `1.0.0`）。
- `--base-url <url>`：自定义下载基址（本地镜像目录或 `file://` 也可）。
- `--no-build`：本地源码安装时跳过 release 构建，复用 `target/release/adytum`。

### 2.2 adytumup（多版本管理）

```sh
scripts/adytumup.sh list-remote
scripts/adytumup.sh install 1.0.0 --prefix ~/.local/share/adytumup
scripts/adytumup.sh use 1.0.0    --prefix ~/.local/share/adytumup
scripts/adytumup.sh current      --prefix ~/.local/share/adytumup
```

布局：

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

构建相关：

- 需要 Rust 1.85+（workspace 的 `rust-version`）。
- 依赖白名单在 `deny.toml`；`cargo deny --offline check` 在 `make ci` 中运行。
- 一次性跑全部门禁：`make ci`（fmt-check → lint → test → deny → cleanroom →
  bench → bench-gate → capi-smoke）。
- 构建产物：`target/release/adytum`；WASM 产物：`examples/wasm/pkg/`。

## 4. 离线包

```sh
scripts/build_offline.sh --out dist
tar tzf dist/adytum-offline-*.tar.gz | head
```

离线包内容：

- `adytum-offline/bin/adytum`；
- `adytum-offline/share/adytum/stdlib/*.m`（stdlib）；
- `adytum-offline/share/adytum/LICENSE`；
- `README.md`、`CHANGELOG.md`。

离线部署：

1. 把 tarball 拷到目标机器；
2. `tar xzf adytum-offline-*.tar.gz -C /opt`；
3. `/opt/adytum-offline/bin/adytum --version`；
4. 二进制会相对自身位置寻找 `share/adytum/stdlib`，无需环境变量。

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
- 包格式：`adytum.json`（name/version/description/deps）+ `+<namespace>/` 函数目录。
- 索引：`registry/index.json`（`scripts/pkg_index.py` 生成），schema
  `adytum.pkgindex/v1`。
- 锁文件：`adytum.lock`（`{"schema":"adytum.lock/v1","packages":{...}}`），
  记录 `version` 与 `sha256`；sha 不一致会拒绝安装。
- 版本约束：`>=1.0`、`<=2`、`>1`、`<2`、`=1.0.0`、`^1.2`（同主版本）。
- 依赖：`deps` 对照索引检查；不匹配报 `no matching version for <dep>`。

示例包（`packages/`，共 6 个）：

- `csvx`（+csvx/rowsum, splitcols）
- `plotx`（+plotx/twice, scale）
- `statsx`（+statsx/rms, meanabs）
- `linalgx`（+linalgx/norminf, outerprod）
- `timex`（+timex/isleap, daysinyear）
- `sigx`（+sigx/hannwin, rmsval）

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
npm install && npx vsce package   # if vsce/npm registry is reachable
npm run package                   # bundled: scripts/package_vsix.py -> adytum-m-1.0.0.vsix
```

- 语法高亮 `syntaxes/adytum.tmLanguage.json`；
- 13 个代码片段 `snippets/adytum.json`；
- 命令 `Adytum: Run Current File`（`adytum run <file>`，输出在 "Adytum" 面板）；
- 配置项 `adytum.binary`（默认 `adytum`）。

## 8. 嵌入与 WASM

- C ABI：`include/adytum.h`、`libadytum` cdylib；冒烟测试 `make capi-smoke`。
- WASM REPL：`scripts/build_wasm.sh`（wasm32-unknown-unknown + wasm-bindgen 0.2.130），
  `scripts/wasm_smoke.sh` 无头 Chromium 冒烟。
- 示例：`examples/embed/{c,python,rust}` 与 `examples/embed/run_all.sh`。
- FFI：`loadlibrary` / `calllib`（宿主平台，最多 4 个 f64 参数，f64 返回值）。

## 9. 验证安装

```sh
adytum --version            # adytum 1.0.0
adytum eval "disp(2+3)"     # 5
adytum eval "disp(zeros(2, 2))"
adytum oracle run --suite core --json
adytum bench --suite smoke --json
```

预期：

- `--version` 与 `Cargo.toml` 的 `workspace.package.version` 一致（当前 `1.0.0`）；
- `oracle run --suite core` → `cases_passed == cases_total`；
- `bench --suite smoke` → 13/13（`jit_cases_passed` 7）。

## 10. 排错

- `adytum: command not found`：把 `<prefix>/bin` 加入 `PATH`。
- `stdlib` 找不到：确认 `<prefix>/share/adytum/stdlib` 存在，或设置 `ADYTUM_PATH`。
- `ADYTUM_JIT=0` / `--jit off`：关闭 Cranelift JIT，与 VM 结果逐位一致。
- 安装校验失败：核对 `SHA256SUMS`；签名失败时确认 `ADYTUM_RELEASE_PUBKEY` 指向
  `docs/release-signing-key.pub`（或你信任的公钥）。
- 版本不一致：检查 `Cargo.toml` 的 `workspace.package.version`（应为 `1.0.0`）。
- 运行错误带 `file:line:col`；`adytum --trace-errors run file.m` 追加调用栈。

## 11. 版本与发布

- 版本真源：`Cargo.toml` 的 `workspace.package.version`（当前 `1.0.0`）。
- 内部版本号固定为 1.0.0；本项目**不使用 git tag 与 GitHub Release**（此前创建的
  tag/Release 已全部删除）。
- 打包产物（多平台 tarball、`SHA256SUMS`、`SHA256SUMS.sig`、`sbom.json`）
  由 `.github/workflows/release.yml` 生成，但不作为 Release 发布。
- 签名验签见 `docs/signing.md`；SBOM 用 `python3 scripts/sbom.py --out sbom.json`。

## 12. 目录结构速览

- `crates/`：17 个 Rust crate（core/syntax/ir/vm/builtins/linalg/mat/mat73/mlx/
  formats/lsp/ffi/jit/wasm/capi/bench/cli）。
- `stdlib/`：`.m` 标准库（300+ 函数，含 `+containers/Map.m`）。
- `corpus/`：自研 Track T 语料与黄金值（`cases/`、`golden/`、`manifest.json`）。
- `docs/`：手册（`manual/`）、参考（`api-reference.md`、`builtins.md`）、
  兼容（`compat.md`）、错误码（`errors.md`）、ADR、RFC、威胁模型、签名说明。
- `examples/`：100 个可运行示例 + `expected/`。
- `packages/`、`registry/`：示例包与索引。
- `scripts/`：门禁与工具（`verify_claims.sh`、`usability_gate.sh`、
  `golden_gate.py`、`bench_gate.py`、`sign_release.sh`、`adytumup.sh` …）。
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
| `ADYTUM_JIT` | `0` 关闭 JIT（等价 `--jit off`）；其它值/未设置则启用 |
| `ADYTUM_PATH` | 追加 `.m` 搜索路径（`:` 分隔） |
| `ADYTUM_PKG_DIR` | 包管理器前缀 |
| `ADYTUMUP_DIR` | adytumup 默认前缀 |
| `ADYTUM_LANG` | `zh` 开启中文帮助/诊断 |
| `ADYTUM_STDLIB` | 指定 stdlib 目录（LSP/工具使用） |
| `ADYTUM_RELEASE_PUBKEY` | 安装/升级时验证 `SHA256SUMS.sig` 的公钥路径 |
| `ADYTUM_SIGNING_KEY` | 签名发布时使用的私钥路径（发布者） |
| `ADYTUM_GUI_SMOKE` | 保留给 gui-smoke（1.x 无 GUI） |

## 15. 命令行常用命令速查

```sh
adytum run file.m              # 运行脚本
adytum eval "disp(2+3)"        # 求值表达式
adytum repl                    # 交互 REPL
adytum parse file.m            # 语法检查
adytum check file.m            # 语义/语法检查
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

## 16. 退出码

- `0`：成功。
- `1`：运行时/验证错误（含 `Adytum:*` 错误标识）。
- `2`：用法错误（未知命令、缺少参数）。
- `3`：校验门禁失败。

## 17. 诊断与日志

- 运行错误默认带 `file:line:col` 位置；函数内错误会保留函数单元名与偏移。
- `--trace-errors`：错误消息后追加 `at <function>` 调用栈行。
- `adytum parse`：输出语法诊断（`A###` 码见 `docs/errors.md`）。
- `adytum lint`：语法诊断 + 自赋值、未使用变量等文本检查。
- `adytum oracle run --suite syntax-errors`：验证错误用例必须报错（7/7）。

## 18. 常见问题（安装相关）

1. **下载失败 / 无网络**：用 `--base-url` 指向本地镜像，或先手动下载资产再
   `scripts/install.sh` 的 `--from-release` 指向本地 base。
2. **签名验证失败**：确认公钥文件与发布签名匹配；`docs/release-signing-key.pub`
   为 1.0.0 的公钥。
3. **`adytum: Permission denied`**：`chmod +x <prefix>/bin/adytum`。
4. **`stdlib` 找不到**（手动拷贝二进制）：把 `stdlib/` 放到二进制同级的
   `../share/adytum/stdlib`，或设置 `ADYTUM_PATH` 指向 `stdlib/`。
5. **`ADYTUM_JIT=0` 结果不一致**：按 `scripts/jit_consistency.sh` 报告处理；
   当前 JIT 与 VM 结果逐位一致。
6. **`pkg install` 报 `adytum.lock sha256 mismatch`**：`adytum.lock` 记录的包
   与现有 tarball 不一致；更新 lock（删除该条目后重装）或换用正确版本。
7. **`pkg install --from-index` 报 `no matching version`**：该包 `deps` 的版本
   约束与索引中的版本不匹配；升级索引或放宽约束。
8. **Windows 上 `install.sh`**：在 Git Bash / MSYS 中运行，或用 WSL。

## 19. 卸载

- `install.sh` 安装：删除 `<prefix>/bin/adytum` 与 `<prefix>/share/adytum/`。
- `adytumup` 安装：删除 `<prefix>` 目录（或 `adytumup use` 切换版本后删对应
  `versions/<ver>`）。
- 包管理器安装：`adytum pkg remove <name> --prefix <dir>`。
- 自编译：`cargo clean`。

## 20. 升级

1. `adytumup install <new-ver>` 并 `adytumup use <new-ver>`；或
2. 重跑 `scripts/install.sh --from-release --version <new-ver>`；
3. 对照 `CHANGELOG.md` 的对应小节（发布正文即 CHANGELOG 该节原文）；
4. 重跑 §9/§13 的验证清单。

## 21. 与系统包管理器的关系

- `adytum` 自身不依赖系统包管理器；`packaging/` 中的配方用于把 release
  tarball 打包成系统包。
- 版本真源仍是 `Cargo.toml`；系统包版本应与之相同（`release_check.sh`
  会对 tag 与版本做一致性检查）。
