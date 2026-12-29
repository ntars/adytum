#!/usr/bin/env bash
# adytumup — minimal version manager for Adytum releases (MB2-07).
#
#   scripts/adytumup.sh list-remote [--base <url-or-dir>]
#   scripts/adytumup.sh install <ver> [--prefix <dir>] [--base <url-or-dir>]
#   scripts/adytumup.sh use <ver> [--prefix <dir>]
#   scripts/adytumup.sh current [--prefix <dir>]
#
# Layout: <prefix>/versions/<ver>/<asset files>, <prefix>/current -> versions/<ver>
# Default prefix: $ADYTUMUP_DIR or ~/.local/share/adytumup.
# Base URL defaults to the GitHub release download endpoint; a local directory
# or file:// URL works too. Downloads are verified against SHA256SUMS and,
# when ADYTUM_RELEASE_PUBKEY is set, against SHA256SUMS.sig.
set -euo pipefail

prefix="${ADYTUMUP_DIR:-${HOME:-}/.local/share/adytumup}"
base="https://github.com/ntars/adytum/releases/download"

usage() { sed -n '2,12p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; }
fail() { printf 'adytumup: %s\n' "$*" >&2; exit 1; }

case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) asset="adytum-Linux-X64" ;;
    Linux-aarch64|Linux-arm64) asset="adytum-Linux-ARM64" ;;
    Darwin-arm64) asset="adytum-macOS-ARM64" ;;
    Darwin-x86_64) asset="adytum-macOS-X64" ;;
    MINGW*|MSYS*|CYGWIN*) asset="adytum-Windows-X64" ;;
    *) fail "unsupported platform $(uname -s)-$(uname -m)" ;;
esac

fetch() { # fetch <url-or-path> <out>
    case "$1" in
        file://*|http://*|https://*) curl -fsSL --connect-timeout 15 --max-time 900 "$1" -o "$2" ;;
        *) cp "$1" "$2" ;;
    esac
}

# Fallback: download a release asset via the GitHub API (works when direct
# github.com downloads are blocked but api.github.com is reachable).
api_fetch_asset() { # ver name out
    local ver="$1" name="$2" out="$3" rel id
    rel=$(curl -fsSL --connect-timeout 15 --max-time 60 \
        "https://api.github.com/repos/ntars/adytum/releases/tags/$ver" 2>/dev/null) || return 1
    id=$(printf '%s' "$rel" | python3 -c "import json,sys
try: d=json.load(sys.stdin)
except Exception: sys.exit(1)
for a in d.get('assets',[]):
    if a.get('name')=='$name':
        print(a['id']); break" 2>/dev/null) || return 1
    [ -n "$id" ] || return 1
    curl -fsSL --connect-timeout 15 --max-time 900 -H "Accept: application/octet-stream" \
        "https://api.github.com/repos/ntars/adytum/releases/assets/$id" -o "$out"
}

cmd="${1:-}"
[ -n "$cmd" ] || { usage; exit 2; }
shift
ver=""
while [ $# -gt 0 ]; do
    case "$1" in
        --prefix) prefix="$2"; shift 2 ;;
        --base) base="$2"; shift 2 ;;
        --help|-h) usage; exit 0 ;;
        -*) fail "unknown option $1" ;;
        *) ver="$1"; shift ;;
    esac
done

case "$cmd" in
    list-remote)
        fetch "$base/" /dev/null 2>/dev/null || true
        if command -v curl >/dev/null 2>&1; then
            curl -fsSL "$base/" 2>/dev/null | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | sort -uV || \
                echo "(cannot list $base; pass --base <dir|url>)"
        fi
        ;;
    install)
        [ -n "$ver" ] || fail "install needs a version"
        tmp="$(mktemp -d)"
        trap 'rm -rf "$tmp"' EXIT
        if ! fetch "$base/$ver/$asset.tar.gz" "$tmp/$asset.tar.gz" 2>/dev/null; then
            api_fetch_asset "$ver" "$asset.tar.gz" "$tmp/$asset.tar.gz" \
                || fail "download failed: $base/$ver/$asset.tar.gz"
        fi
        if ! fetch "$base/$ver/SHA256SUMS" "$tmp/SHA256SUMS" 2>/dev/null; then
            api_fetch_asset "$ver" "SHA256SUMS" "$tmp/SHA256SUMS" || fail "download SHA256SUMS failed"
        fi
        want="$(grep " $asset.tar.gz\$" "$tmp/SHA256SUMS" | awk '{print $1}' | head -1)"
        [ -n "$want" ] || fail "no SHA256SUMS entry for $asset.tar.gz"
        if command -v sha256sum >/dev/null 2>&1; then
            got="$(sha256sum "$tmp/$asset.tar.gz" | awk '{print $1}')"
        else
            got="$(shasum -a 256 "$tmp/$asset.tar.gz" | awk '{print $1}')"
        fi
        [ "$got" = "$want" ] || fail "sha256 mismatch for $asset.tar.gz (expected $want, got $got)"
        if [ -n "${ADYTUM_RELEASE_PUBKEY:-}" ]; then
            if ! fetch "$base/$ver/SHA256SUMS.sig" "$tmp/SHA256SUMS.sig" 2>/dev/null; then
                api_fetch_asset "$ver" "SHA256SUMS.sig" "$tmp/SHA256SUMS.sig" || fail "download SHA256SUMS.sig failed"
            fi
            here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
            ADYTUM_RELEASE_PUBKEY="$ADYTUM_RELEASE_PUBKEY" bash "$here/verify_signature.sh" "$tmp" \
                || fail "signature verification failed"
        fi
        mkdir -p "$prefix/versions"
        rm -rf "$prefix/versions/$ver"
        mkdir -p "$prefix/versions/$ver"
        tar xzf "$tmp/$asset.tar.gz" -C "$prefix/versions/$ver"
        mkdir -p "$prefix/versions/$ver/bin"
        ln -sfn "$prefix/versions/$ver/$asset/adytum" "$prefix/versions/$ver/bin/adytum"
        ln -sfn "$prefix/versions/$ver" "$prefix/current"
        printf 'installed adytum %s into %s (current)\n' "$ver" "$prefix/versions/$ver"
        ;;
    use)
        [ -n "$ver" ] || fail "use needs a version"
        [ -d "$prefix/versions/$ver" ] || fail "version $ver is not installed"
        ln -sfn "$prefix/versions/$ver" "$prefix/current"
        printf 'current adytum -> %s\n' "$ver"
        ;;
    current)
        [ -L "$prefix/current" ] || fail "no current version selected"
        v="$(basename "$(readlink "$prefix/current")")"
        echo "$v"
        "$prefix/current/$asset/adytum" --version 2>/dev/null || true
        ;;
    *)
        usage
        exit 2
        ;;
esac
