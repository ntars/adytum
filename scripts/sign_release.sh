#!/usr/bin/env bash
# Signs <dist-dir>/SHA256SUMS with a user-supplied private key (MB-09).
#
# Usage: ADYTUM_SIGNING_KEY=<private-key-file> scripts/sign_release.sh <dist-dir>
# Output: <dist-dir>/SHA256SUMS.sig (detached binary signature)
# Ed25519 keys use `pkeyutl -rawin`; RSA/ECDSA keys use `dgst -sha256 -sign`.
set -euo pipefail
dist="${1:?usage: sign_release.sh <dist-dir>}"
key="${ADYTUM_SIGNING_KEY:-}"
[ -n "$key" ] || { echo "sign_release: set ADYTUM_SIGNING_KEY to a private key file" >&2; exit 1; }
[ -f "$key" ] || { echo "sign_release: key file not found" >&2; exit 1; }
command -v openssl >/dev/null 2>&1 || { echo "sign_release: openssl is required" >&2; exit 1; }
[ -f "$dist/SHA256SUMS" ] || { echo "sign_release: $dist/SHA256SUMS missing" >&2; exit 1; }
info=$(openssl pkey -in "$key" -text -noout 2>/dev/null | head -2 || true)
case "$info" in
  *ED25519*|*Ed25519*)
    openssl pkeyutl -sign -inkey "$key" -rawin \
      -in "$dist/SHA256SUMS" -out "$dist/SHA256SUMS.sig" ;;
  *)
    openssl dgst -sha256 -sign "$key" \
      -out "$dist/SHA256SUMS.sig" "$dist/SHA256SUMS" ;;
esac
echo "sign_release: wrote $dist/SHA256SUMS.sig"
