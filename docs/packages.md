# Packages (MB-07)

## Format

An Adytum package is a directory with `adytum.json`:

```json
{ "name": "plotx", "version": "1.0.0", "description": "..." }
```

Functions live in a `+<namespace>/` folder (`+plotx/twice.m`), so they are
called as `plotx.twice(...)` or after `import plotx.*` as `twice(...)`.

## CLI

```
adytum pkg install <path> [--prefix <dir>]
adytum pkg list [--prefix <dir>]
adytum pkg remove <name> [--prefix <dir>]
adytum pkg info <name> [--prefix <dir>]
```

The default prefix is `$ADYTUM_PKG_DIR`, else `$XDG_DATA_HOME/adytum/packages`,
else `~/.local/share/adytum/packages`. `install` copies the package directory
and updates `<prefix>/index.json`; `remove` deletes the directory and the index
entry (removal makes calls fail with `Adytum:UndefinedFunction`).

Installed package roots are added to the search path automatically at
startup, and each package can also be used with `addpath` or `ADYTUM_PATH`.

## Example packages

- `packages/plotx` (`+plotx/twice.m`, `+plotx/scale.m`)
- `packages/statsx` (`+statsx/meanabs.m`, `+statsx/rms.m`)
- `packages/csvx` (`+csvx/rowsum.m`, `+csvx/splitcols.m`)

```sh
export ADYTUM_PKG_DIR=/tmp/adtpkg
adytum pkg install packages/plotx
adytum eval "import plotx.*; disp(twice(3))"   # 6
adytum pkg list
adytum pkg remove plotx
```

## Packaging, lock file and index (MB2-10, 2026-12-29)

```
adytum pkg pack <dir> [--out <file.tgz>]      # dir -> <name>-<version>.tgz (ustar + gzip, pure Rust)
adytum pkg publish --dry-run <dir>            # validate adytum.json -> index entry JSON (offline)
adytum pkg install <dir|file.tgz|name> [--prefix <dir>] [--from-index <index.json>]
adytum pkg list|remove|info ...
```

- `adytum.json` fields used: `name`, `version`, optional `description`,
  optional `deps` (`{"plotx": ">=1.0,<2"}`).
- **Version constraints** (comma separated): `>=1.0`, `<=2`, `>1`, `<2`,
  `=1.0.0`, `^1.2` (same major). When installing from an index the declared
  `deps` are checked against the index versions; no match is an error
  (`no matching version for <dep> (<constraint>)`).
- **`adytum.lock`** (in the current directory): `{"schema": "adytum.lock/v1",
  "packages": {name: {"version": ..., "sha256": ...}}}`. `pkg install`
  records the entry; a later install whose package sha256 differs from the
  lock is refused (`adytum.lock sha256 mismatch for <name>`). Removing the
  lock and re-installing gives the same result.
- **Index** (`registry/index.json`, schema `adytum.pkgindex/v1`):
  `{"packages": {name: {"versions": {ver: {"tarball": "...", "sha256": "..."}}}}}`.
  Generate it from `packages/*` with `python3 scripts/pkg_index.py` (writes
  `registry/index.json` + `registry/tarballs/*.tgz`).
  `pkg install <name> --from-index registry/index.json` picks the highest
  version, verifies the sha256 and unpacks it.
- `packages/` ships six example packages: `csvx`, `plotx`, `statsx`,
  `linalgx`, `timex`, `sigx` (each with `adytum.json` + `+<ns>/` functions).
