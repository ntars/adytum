# Adytum VS Code extension (template)

Syntax highlighting for `.m` and a client that spawns `adytum lsp`
(minimal LSP: initialize, didOpen/didChange diagnostics, completion).

```sh
cd editors/vscode && npm install && npx vsce package   # if npm is available
```

The language server is `adytum lsp` (JSON-RPC over stdio, tested by the
`adytum-lsp` unit test).
