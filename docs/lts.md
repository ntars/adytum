# Long-term support (LTS) policy

- An **LTS** line is cut once every 12 months from `main` (version `X.0.0`).
- Each LTS line receives maintenance and security patches for **18 months**
  after its release; non-LTS minor releases receive fixes for the next minor
  release only.
- Security reports follow `SECURITY.md`; fixes are backported to all
  supported LTS lines.
- Patch releases never change the `.m` language semantics, CLI flags or C ABI
  (see `docs/versioning.md`).

## Supported lines

| Line | Status | Support window |
|---|---|---|
| 1.0.x | current LTS (initial public line) | 18 months from 2026-12-23 |

Check: `bash scripts/release_check.sh --all` and
`bash scripts/verify_claims.sh` must pass on every supported line before a
patch release is published.
