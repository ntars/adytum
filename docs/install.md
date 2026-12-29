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

## Version manager (`adytumup`)

```sh
scripts/adytumup.sh list-remote
scripts/adytumup.sh install 1.0.0 --prefix ~/.local/share/adytumup
scripts/adytumup.sh use 1.0.0 --prefix ~/.local/share/adytumup
scripts/adytumup.sh current --prefix ~/.local/share/adytumup
```

`adytumup` installs a release tarball into `<prefix>/versions/<ver>/` and
points `<prefix>/current` at it (`<prefix>/current/bin/adytum` works). It
verifies the tarball against `SHA256SUMS` and, when `ADYTUM_RELEASE_PUBKEY` is
set, verifies `SHA256SUMS.sig` with `scripts/verify_signature.sh`.
`--base <dir|url>` overrides the download base (a local mirror directory is
accepted), e.g. for air-gapped installs.

## Platform matrix (release.yml, 2026-12-29)

The release build matrix covers five targets: `ubuntu-latest` (Linux X64),
`ubuntu-24.04-arm` (Linux ARM64), `macos-latest` (macOS ARM64), `macos-15-intel`
(macOS X64) and `windows-latest` (Windows X64); assets are named
`adytum-<OS>-<ARCH>.tar.gz` plus `SHA256SUMS` (+ optional `SHA256SUMS.sig`).
