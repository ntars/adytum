# Corpus

Self-contained `.m` cases used by Track T and the syntax corpus.

- All cases under `corpus/cases/` are written by Adytum contributors and are
  MIT-licensed.
- External corpora (for example the GNU Octave test suite or open-source `.m`
  packages) are **registered by source and hash only** in `sources.json`;
  their files never enter this repository because they are GPL/other-licensed.
- `manifest.json` lists every in-repository case with its SHA-256, license and
  origin.
- `cases/<suite>/<topic>/<case>.m` – one self-contained case per file; optional
  `<case>.json` next to it carries `tolerance`, `note` or `tags`.

## Layout

```
corpus/
  manifest.json   # index of in-repo cases (MIT)
  sources.json    # external sources, registry only
  cases/
    syntax/       # M1 parse-only cases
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
      "path": "cases/syntax/01_assignment.m",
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

