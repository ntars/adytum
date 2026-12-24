#!/usr/bin/env bash
# Installs the Adytum runtime into a prefix without requiring root.
#
#   scripts/install.sh [--prefix <dir>] [--release|--debug] [--no-build]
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

install -d "$prefix/bin" "$prefix/share/adytum/stdlib"
install -m 0755 "$binary" "$prefix/bin/adytum"
cp -R "$root/stdlib/." "$prefix/share/adytum/stdlib/"
install -m 0644 "$root/LICENSE" "$prefix/share/adytum/LICENSE"

printf 'installed adytum into %s\n' "$prefix"
"$prefix/bin/adytum" --version
