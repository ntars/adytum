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

## Release 1.0.0 signature (2026-12-29)

- `SHA256SUMS.sig` (64 bytes, Ed25519) is attached to the 1.0.0 release.
- Public key: `docs/release-signing-key.pub`
  (SHA-256 of the DER-encoded public key:
  `653db7c1a237b53ed51abe7f73a111b5c1ca678163a319bb334b0a2b521900d7`).
- Verify locally:

```sh
curl -LO https://github.com/ntars/adytum/releases/download/1.0.0/SHA256SUMS
curl -LO https://github.com/ntars/adytum/releases/download/1.0.0/SHA256SUMS.sig
ADYTUM_RELEASE_PUBKEY=docs/release-signing-key.pub scripts/verify_signature.sh .
```

- The private key used for this signature is not stored in the repository.
- `scripts/verify_sums.sh` still checks the per-tarball SHA-256 values; the
  signature proves `SHA256SUMS` came from the release key.
