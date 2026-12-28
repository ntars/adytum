# FAQ

1. **Is Adytum MATLAB?** No. It is an independent MIT project with a compatible
   `.m` language subset; MATLAB is a MathWorks trademark.
2. **Which version is current?** 1.0.0 (`Cargo.toml` is the single source of truth).
3. **How do I install?** `scripts/install.sh --from-release --version 1.0.0`.
4. **Does it need network at runtime?** No (`docs/telemetry.md`).
5. **Where is the standard library?** `stdlib/*.m`, resolved relative to the binary.
6. **How do I get help?** `adytum eval "help <name>"` or `docs/api-reference.md`.
7. **Can it run MATLAB's `.mat` files?** Yes: v5/v6/v7/v7.3 self-developed reader/writer.
8. **Can it read `.slx` / `.mlx` / `.fig`?** File-level inspection via `adytum formats`.
9. **Is there a GUI?** No; headless SVG/PNG rendering (`saveas`).
10. **What about GPU?** CPU simulation only in 1.x (`docs/compat.md`).
11. **How do I check performance?** `adytum bench --suite perf --json`.
12. **How do I run the test gates?** `make ci`, `scripts/usability_gate.sh`.
13. **How do I disable the JIT?** `ADYTUM_JIT=0` or `adytum --jit off`.
14. **Is Chinese supported?** Yes: `ADYTUM_LANG=zh` (`docs/compat.md`).
15. **How do I report a bug or security issue?** GitHub issue templates /
    `SECURITY.md`.
16. **Where is the release history?** `CHANGELOG.md`.
17. **What platforms are supported?** Linux x86_64, macOS ARM64/x86_64, Windows x86_64.
18. **Is there a package manager?** Recipes in `packaging/`; built-in packages not yet.

19. **Is there a language server?** Yes: `adytum lsp` (LSP over stdio:
    diagnostics + completion); a VS Code client template is in
    `editors/vscode/`.
20. **Can I install packages?** Yes: `adytum pkg install <path>` (see
    `docs/packages.md`, example packages under `packages/`).
21. **Can I call C libraries?** Yes on host builds: `loadlibrary` / `calllib`
    (up to 4 f64 args, f64 result); not available on wasm
    (`docs/embedding.md`).
22. **How is code coverage measured?** `bash scripts/coverage.sh` runs
    `-C instrument-coverage` for adytum-syntax (measured 65.79%, floor 50).
23. **How do I check the JIT vs VM consistency?** `ADYTUM_JIT=0` or
    `adytum --jit off`; `bash scripts/jit_consistency.sh` compares verdicts.
