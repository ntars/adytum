# Installing Adytum

## From a release (recommended)

```sh
scripts/install.sh --from-release --version 1.0.0 --prefix ~/.local
```

The script downloads `adytum-<OS>-<ARCH>.tar.gz` and `SHA256SUMS` from the
GitHub release, verifies the SHA-256 checksum (mismatch aborts), extracts the
binary and the `stdlib/` directory into
`<prefix>/bin/adytum` and `<prefix>/share/adytum/stdlib/`.

Platforms: Linux x86_64, macOS ARM64/x86_64, Windows x86_64.

## From source

```sh
scripts/install.sh --prefix ~/.local            # builds release first
scripts/install.sh --no-build --prefix ~/.local # reuse target/release/adytum
```

## Offline bundle

```sh
scripts/build_offline.sh --out dist
tar xzf dist/adytum-offline-1.0.0.tar.gz -C /opt
```

The bundle layout is `bin/adytum`, `share/adytum/stdlib/...`,
`share/adytum/LICENSE`, `README.md`, `CHANGELOG.md`.

## Container

```sh
docker build -t adytum:1.0.0 .
docker run --rm adytum:1.0.0 eval "disp(1+1)"
```

## Package manager recipes

Templates live under `packaging/` (Homebrew, winget, Scoop, Debian, RPM).
`python3 scripts/check_packaging.py` validates their required fields.

## WASM

`scripts/build_wasm.sh` builds the browser package under `examples/wasm/pkg/`.
