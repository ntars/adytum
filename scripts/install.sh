#!/usr/bin/env bash
# Installs the Adytum runtime into a prefix without requiring root.
#
#   scripts/install.sh [--prefix <dir>] [--release|--debug] [--no-build]
#   scripts/install.sh --from-release --version <ver> [--base-url <url>] [--prefix <dir>]
#
# Layout under <prefix> (default: $HOME/.local):
#   bin/adytum                    the CLI binary
#   share/adytum/stdlib/          the .m standard library
#   share/adytum/LICENSE          license text
#
# The binary resolves the standard library from
# `$PREFIX/share/adytum/stdlib` relative to its own location (see
# `default_path_dirs` in adytum-vm), so no environment variable is needed
# after installation.
set -euo pipefail

fail() {
    printf 'install.sh: %s\n' "$*" >&2
    exit 1
}

repo_root() {
    cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd
}

prefix="${HOME:-}/.local"
profile="release"
build=1
from_release=0
version=""
base_url=""

while [ $# -gt 0 ]; do
    case "$1" in
        --prefix)
            [ $# -ge 2 ] || fail '--prefix requires a directory'
            prefix="$2"
            shift 2
            ;;
        --prefix=*)
            prefix="${1#--prefix=}"
            shift
            ;;
        --release)
            profile="release"
            shift
            ;;
        --debug)
            profile="debug"
            shift
            ;;
        --no-build)
            build=0
            shift
            ;;
        --from-release)
            from_release=1
            shift
            ;;
        --version)
            [ $# -ge 2 ] || fail '--version requires a value'
            version="$2"
            shift 2
            ;;
        --base-url)
            [ $# -ge 2 ] || fail '--base-url requires a value'
            base_url="$2"
            shift 2
            ;;
        -h|--help)
            sed -n '2,14p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        *)
            fail "unknown argument: $1"
            ;;
    esac
done

[ -n "$prefix" ] || fail 'prefix is empty'

if [ "$from_release" -eq 1 ]; then
    [ -n "$base_url" ] || {
        [ -n "$version" ] || fail '--from-release needs --version or --base-url'
        base_url="https://github.com/ntars/adytum/releases/download/${version}"
    }
    os="$(uname -s)"
    arch="$(uname -m)"
    case "$os-$arch" in
        Linux-x86_64) name="adytum-Linux-X64" ;;
        Darwin-arm64) name="adytum-macOS-ARM64" ;;
        Darwin-x86_64) name="adytum-macOS-X64" ;;
        MINGW*|MSYS*|CYGWIN*) name="adytum-Windows-X64" ;;
        *) fail "unsupported platform $os-$arch" ;;
    esac
    tmp="$(mktemp -d)"
    trap 'rm -rf "$tmp"' EXIT
    curl -fsSL "$base_url/$name.tar.gz" -o "$tmp/$name.tar.gz" || fail "download failed: $base_url/$name.tar.gz"
    curl -fsSL "$base_url/SHA256SUMS" -o "$tmp/SHA256SUMS" || fail "download SHA256SUMS failed"
    if [ -n "${ADYTUM_RELEASE_PUBKEY:-}" ]; then
        curl -fsSL "$base_url/SHA256SUMS.sig" -o "$tmp/SHA256SUMS.sig" || fail "download SHA256SUMS.sig failed (release may be unsigned)"
        ADYTUM_RELEASE_PUBKEY="$ADYTUM_RELEASE_PUBKEY" bash "$(dirname "${BASH_SOURCE[0]}")/verify_signature.sh" "$tmp" || fail "release signature verification failed"
    fi
    expected="$(grep " $name.tar.gz\$" "$tmp/SHA256SUMS" | awk '{print $1}' | head -1)"
    [ -n "$expected" ] || fail "no SHA256SUMS entry for $name.tar.gz"
    if command -v sha256sum >/dev/null 2>&1; then
        actual="$(sha256sum "$tmp/$name.tar.gz" | awk '{print $1}')"
    else
        actual="$(shasum -a 256 "$tmp/$name.tar.gz" | awk '{print $1}')"
    fi
    [ "$actual" = "$expected" ] || fail "sha256 mismatch for $name.tar.gz (expected $expected, got $actual)"
    tar xzf "$tmp/$name.tar.gz" -C "$tmp"
    install -d "$prefix/bin" "$prefix/share/adytum/stdlib" "$prefix/share/adytum/docs/manual"
    install -m 0755 "$tmp/$name/adytum" "$prefix/bin/adytum"
    if [ -d "$tmp/$name/stdlib" ]; then
        cp -R "$tmp/$name/stdlib/." "$prefix/share/adytum/stdlib/"
    fi
    if [ -f "$tmp/$name/LICENSE" ]; then
        install -m 0644 "$tmp/$name/LICENSE" "$prefix/share/adytum/LICENSE"
    fi
    printf 'installed adytum %s into %s\n' "${version:-release}" "$prefix"
    "$prefix/bin/adytum" --version
    exit 0
fi

root="$(repo_root)"
cd "$root"

if [ "$build" -eq 1 ]; then
    if [ "$profile" = "release" ]; then
        cargo build --release --locked -p adytum-cli
    else
        cargo build --locked -p adytum-cli
    fi
fi

binary="$root/target/$profile/adytum"
[ -f "$binary" ] || fail "binary not found at $binary (build it first or drop --no-build)"

install -d "$prefix/bin" "$prefix/share/adytum/stdlib" "$prefix/share/adytum/docs/manual"
install -m 0755 "$binary" "$prefix/bin/adytum"
cp -R "$root/stdlib/." "$prefix/share/adytum/stdlib/"
cp -R "$root/docs/manual/." "$prefix/share/adytum/docs/manual/"
install -m 0644 "$root/LICENSE" "$prefix/share/adytum/LICENSE"

printf 'installed adytum into %s\n' "$prefix"
"$prefix/bin/adytum" --version
