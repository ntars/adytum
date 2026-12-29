# Adytum `.m` VS Code extension

Syntax highlighting (full keyword set, Chinese identifiers), snippets,
an LSP client that spawns `adytum lsp` (diagnostics, hover, definition,
document symbols, rename, signature help, completion) and a
**Adytum: Run Current File** command (`adytum run <file>`, output shown in
the "Adytum" output channel).

## Package

```sh
# vsce, when installed:
cd editors/vscode && npx vsce package
# or the bundled packer (no network needed; writes adytum-m-1.0.0.vsix):
cd editors/vscode && npm run package
# tarball:
cd editors/vscode && npm pack
```

Requires the `adytum` binary on `PATH` (or set `adytum.binary`).
