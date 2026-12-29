#!/usr/bin/env bash
# Verifies <dist-dir>/SHA256SUMS.sig with a public key (MB-09).
#
# Usage: ADYTUM_RELEASE_PUBKEY=<public-key-file> scripts/verify_signature.sh <dist-dir>
set -euo pipefail
dist="${1:?usage: verify_signature.sh <dist-dir>}"
pub="${ADYTUM_RELEASE_PUBKEY:-}"
[ -n "$pub" ] || { echo "verify_signature: set ADYTUM_RELEASE_PUBKEY to a public key file" >&2; exit 1; }
[ -f "$pub" ] || { echo "verify_signature: public key file not found" >&2; exit 1; }
command -v openssl >/dev/null 2>&1 || { echo "verify_signature: openssl is required" >&2; exit 1; }
[ -f "$dist/SHA256SUMS" ] || { echo "verify_signature: $dist/SHA256SUMS missing" >&2; exit 1; }
[ -f "$dist/SHA256SUMS.sig" ] || { echo "verify_signature: $dist/SHA256SUMS.sig missing" >&2; exit 1; }
info=$(openssl pkey -pubin -in "$pub" -text -noout 2>/dev/null | head -2 || true)
case "$info" in
  *ED25519*|*Ed25519*)
    openssl pkeyutl -verify -pubin -inkey "$pub" -rawin \
      -in "$dist/SHA256SUMS" -sigfile "$dist/SHA256SUMS.sig" ;;
  *)
    openssl dgst -sha256 -verify "$pub" \
      -signature "$dist/SHA256SUMS.sig" "$dist/SHA256SUMS" ;;
esac
echo "verify_signature: ok"
