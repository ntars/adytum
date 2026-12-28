# 00 安装与首次运行

- 发布安装：`scripts/install.sh --from-release --version 1.0.0 --prefix ~/.local`
- 源码构建：`cargo build --release -p adytum-cli` → `target/release/adytum`
- 试跑：`adytum eval "disp(2+3)"` → `5`
- 运行脚本：`adytum script.m`（支持 `#!/usr/bin/env adytum`）
- 交互：`adytum repl`
- 查看帮助：`adytum eval "help plot"`；`adytum --help`
- 中文输出：`ADYTUM_LANG=zh adytum eval "help plot"`

详见 `docs/quickstart.md` 与 `docs/install.md`。
