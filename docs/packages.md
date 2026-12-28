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
