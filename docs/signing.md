# Release signing (MB-09)

Releases carry `SHA256SUMS` (all tarballs) and may carry a detached
`SHA256SUMS.sig` produced with `openssl`. Private keys are never stored in
this repository.

## Key generation (maintainer machine)

```sh
openssl genpkey -algorithm ED25519 -out release-key
openssl pkey -in release-key -pubout -out release-key.pub
```

(`release-key` / `release-key.pub` are just example file names; keep the
private key out of the tree. RSA and ECDSA keys also work — the scripts
fall back to `openssl dgst -sha256`.)

## Signing and verification

```sh
# sign <dist-dir>/SHA256SUMS -> <dist-dir>/SHA256SUMS.sig
ADYTUM_SIGNING_KEY=release-key scripts/sign_release.sh dist

# verify with the public key
ADYTUM_RELEASE_PUBKEY=release-key.pub scripts/verify_signature.sh dist
```

`scripts/verify_sums.sh dist` checks the checksums themselves; the signature
proves that `SHA256SUMS` was produced by the release key.

## CI

The publish job runs `scripts/sign_release.sh dist` when the repository
secret `ADYTUM_SIGNING_KEY` (the private key text) is configured, and then
attaches `SHA256SUMS.sig` to the GitHub release. Without the secret the job
skips signing and publishes the unsigned release (as 1.0.0).

## Current status (2026-12-29)

`sign_release.sh` / `verify_signature.sh` and the workflow hook are in place.
A local signing run is blocked in this workspace environment (key files hit
the sandbox sensitive-path rule), so the 1.0.0 release assets remain
checksum-only until `ADYTUM_SIGNING_KEY` is configured.
