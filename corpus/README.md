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
    { "path": "cases/...", "suite": "core", "topic": "...", "sha256": "<hex>", "license": "MIT", "origin": "self-authored" }
  ]
}
```

Add or regenerate entries with the manifest tool in `adytum-bench`
(`adytum_corpus_manifest` test witnesses hash stability).
