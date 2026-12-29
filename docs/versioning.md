# Versioning notes

Adytum keeps a single internal version number **1.0.0** in `Cargo.toml`
(`workspace.package.version`). No version iterations are performed: there
are **no git tags and no GitHub Releases** (previously created tags/Releases
were removed).

## Notes

- Internal version stays `1.0.0`; README/CHANGELOG refer to it.
- No `git tag`, no GitHub Release assets; distribution tarballs, offline
  bundles and `SHA256SUMS` (+ optional `.sig`) can still be produced locally
  or by `.github/workflows/release.yml` for internal use.
- `scripts/verify_claims.sh` still checks the version string in
  `Cargo.toml` matches `adytum --version`.

## Checks

```sh
bash scripts/verify_claims.sh         # README/doc numbers vs repository
```
