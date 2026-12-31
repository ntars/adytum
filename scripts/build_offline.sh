#!/usr/bin/env bash
# Builds an offline distribution tarball:
#   bin/adytum, share/adytum/stdlib/..., share/adytum/LICENSE, README.md, CHANGELOG.md
#
#   scripts/build_offline.sh [--out dist]
set -euo pipefail
out="dist"
while [ $# -gt 0 ]; do
    case "$1" in
        --out) out="$2"; shift 2 ;;
        -h|--help) sed -n '2,6p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) echo "build_offline: unknown argument $1" >&2; exit 2 ;;
    esac
done
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
version="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)"
bin="target/release/adytum"
[ -x "$bin" ] || { echo "build_offline: $bin missing; run cargo build --release first" >&2; exit 1; }
stage="$out/adytum-offline"
rm -rf "$stage"
mkdir -p "$stage/bin" "$stage/share/adytum/stdlib" "$stage/share/adytum/docs/manual"
install -m 0755 "$bin" "$stage/bin/adytum"
cp -R stdlib/. "$stage/share/adytum/stdlib/"
cp -R docs/manual/. "$stage/share/adytum/docs/manual/"
install -m 0644 LICENSE "$stage/share/adytum/LICENSE"
cp README.md CHANGELOG.md "$stage/"
tarball="$out/adytum-offline-${version}.tar.gz"
( cd "$out" && tar czf "adytum-offline-${version}.tar.gz" adytum-offline )
echo "offline bundle: $tarball"
