# Corpus

Self-contained `.m` cases used by Track T and the syntax corpus.

- All cases, goldens and metadata under `corpus/` are written by Adytum
  contributors and are MIT-licensed (自研语料，不引入任何外部语料或外部测试套件).
- `sources.json` declares the self-developed origin; no third-party corpus or
  foreign test suite is used or registered.
- `manifest.json` lists every in-repository case with its SHA-256, license and
  origin.
- `cases/<suite>/<topic>/<case>.m` – one self-contained case per file; optional
  `<case>.json` next to it carries `tolerance`, `note` or `tags`.

## Layout

```
corpus/
  manifest.json   # index of in-repo cases (MIT)
  sources.json    # self-developed origin declaration
  syntax/         # M1 parse-only cases (consumed by adytum-syntax tests, not oracle)
  syntax-errors/  # M1 error cases
  syntax/golden/  # AST snapshot goldens for adytum-syntax tests
  cases/
    core/         # M2 value/VM semantics (Track T)
    builtins/     # M3 builtins (Track T)
    linalg/       # M4 linear algebra (Track T)
```

## Manifest schema

```json
{
  "schema": "adytum.corpus/v1",
  "license": "MIT",
  "origin": "self-authored",
  "entries": [
    {
      "path": "syntax/01_assignment.m",
      "suite": "syntax",
      "topic": "assignment",
      "expect": "ok",
      "sha256": "<hex>",
      "license": "MIT",
      "origin": "self-authored"
    }
  ]
}
```

`expect` is `"ok"` (must parse with zero diagnostics) or `"error"` (must
produce at least one diagnostic). `adytum-bench` provides `sha256_hex` and
`verify_manifest` so the manifest stays honest; a test in that crate checks
every entry against the files on disk.

