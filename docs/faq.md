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
24. **Does Adytum need MATLAB or Octave installed?** No. Everything (lexer,
    parser, VM, JIT, linalg, graphics) is self-authored Rust.
25. **What does `adytum --version` print?** `adytum 1.0.0` (the internal
    workspace version); no git tags or GitHub Releases are used.
26. **How do I run a script?** `adytum run file.m`, `adytum file.m`, or a
    shebang `#!/usr/bin/env adytum`.
27. **How do I evaluate an expression?** `adytum eval "disp(2+3)"`.
28. **Where is the standard library?** `stdlib/*.m` (loaded automatically);
    `help` lists builtins and stdlib functions.
29. **Which linear algebra is built in?** `\`, `inv`, `lu`, `qr`, `chol`,
    `svd`, `eig`, `det`, `rank`, `pinv`, `cond` (self-authored kernels).
30. **Is there a JIT?** Yes: Cranelift-based scalar + array tier, self-recursive
    calls; `--jit off` / `ADYTUM_JIT=0` falls back to the VM with identical
    results (`scripts/jit_consistency.sh`).
31. **Is there a GPU backend?** No — 1.x is CPU simulation only (ADR 0015):
    `gpuDeviceCount()` is 0 and `gpuArray` is the identity.
32. **Is `parfor` parallel?** No — sequential in 1.x (ADR 0017);
    `maxNumCompThreads()` returns 1.
33. **Can I show a figure window?** No — 1.x is headless (ADR 0016); export
    with `saveas`/`print` to `.png`, `.svg`, `.pdf` or `.eps`
    (`print(...,'-deps')`), or `exportgraphics`.
34. **How do I export a plot?** `figure('Visible','off'); plot(1:9);
    saveas(gcf,'out.svg')` (also `.png`, `.pdf`, `.eps`).
35. **What data files can I read?** CSV/TSV (`readmatrix`/`readtable`),
    `.xlsx` (`xlsxread`/`readcell`/`sheetnames`), `.mat` v5/v6/v7.3
    (`load`/`save`), JSON (`jsonencode`/`jsondecode`).
36. **Does Adytum write `.mat` v7.3?** No — reading v7.3 is supported; v7.3
    writing is out of scope (`docs/compat.md`).
37. **Are `.mlx`/`.fig`/`.slx`/`.p` understood?** File-level: `adytum formats
    inspect|extract|render|disasm`.
38. **How do I embed Adytum in another program?** C ABI (`include/adytum.h`,
    `make capi-smoke`), or the WASM REPL (`examples/wasm`), or FFI via
    `loadlibrary`/`calllib` (host builds).
39. **How do I install a package?** `adytum pkg install <dir|file.tgz|name>
    --from-index registry/index.json`; `pkg pack` builds a `.tgz`;
    `adytum.lock` pins version+sha256.
40. **How do I manage multiple versions?** `scripts/adytumup.sh
    list-remote|install|use|current` (verifies `SHA256SUMS` and `.sig`).
41. **How are releases signed?** `SHA256SUMS.sig` (Ed25519) verified with
    `docs/release-signing-key.pub` (`docs/signing.md`).
42. **How do I report a security issue?** Privately per `SECURITY.md`
    (acknowledge within 7 days); see `docs/threat-model.md` for the surfaces.
43. **What is the error-code dictionary?** `docs/errors.md` (A-codes syntax,
    E-codes runtime, `Adytum:*` identifiers).
44. **How do I see more details for an error?** `adytum --trace-errors run
    file.m` appends the function call stack; `adytum lint file.m` checks
    common issues.
45. **Is there an LSP?** Yes: `adytum lsp` (hover, definition, document
    symbols, rename, signature help, completion, formatting); VS Code client
    in `editors/vscode` (`npm run package` builds a `.vsix`).
46. **What is `adytum fmt`?** A canonical whitespace formatter
    (`adytum fmt [--check] file.m`).
47. **Can I use Chinese identifiers / output?** Identifiers in Chinese are
    allowed; `ADYTUM_LANG=zh` switches help/diagnostics to Chinese.
48. **What are the test suites?** Track T oracle: `adytum oracle run --suite
    <core|builtins|linalg|program|sparse|lang|toolbox|io|table|gpu|formats|plot|syntax|syntax-errors>`;
    `make ci` runs fmt/clippy/tests/deny/cleanroom/bench/bench-gate/capi.
49. **How do I add a golden case?** Add `corpus/cases/<suite>/*.m` and run
    `adytum oracle record --suite <suite>`, then update the counts in docs
    (`scripts/verify_claims.sh` checks them).
50. **Where are the docs?** `docs/` (manual 00–06, api-reference, builtins,
    compat, errors, signing, threat-model, packages, adr, rfc).
51. **What are the performance baselines?** `bench/baseline.json` (perf),
    `bench/big_baseline.json` (big), `bench/scale_baseline.json` (scale rss),
    `bench/usability_baseline.json`; `scripts/bench_gate.py` gates them.
52. **Can I run without network?** Yes: no telemetry, no network calls;
    `pkg` installs from local paths/indexes only.
53. **What is the license?** MIT (`LICENSE`); the corpus and goldens are
    self-authored (`docs/provenance.md`).
54. **How do I build from source?** `cargo build --release --locked -p
    adytum-cli` or `scripts/install.sh --prefix ~/.local`.
55. **Where do I report bugs?** GitHub issues using the templates in
    `.github/ISSUE_TEMPLATE`; see `CONTRIBUTING.md`.
