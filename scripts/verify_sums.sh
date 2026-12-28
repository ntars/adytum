#!/usr/bin/env bash
# Verifies files in a release directory against SHA256SUMS (MB-09).
# Usage: scripts/verify_sums.sh <dist-dir>
set -euo pipefail
dist="${1:?usage: verify_sums.sh <dist-dir>}"
[ -f "$dist/SHA256SUMS" ] || { echo "verify_sums: $dist/SHA256SUMS missing" >&2; exit 1; }
if command -v sha256sum >/dev/null 2>&1; then
    ( cd "$dist" && sha256sum -c SHA256SUMS )
else
    ( cd "$dist" && shasum -a 256 -c SHA256SUMS )
fi
