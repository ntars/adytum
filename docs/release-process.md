> 已停用：本项目**不使用 git tag 与 GitHub Release**（内部版本固定 1.0.0）。以下流程仅作历史记录保留，不再执行。

# Release process

1. **Prepare** on `main`: update `Cargo.toml` version, README/README.zh-CN
   version lines, `CHANGELOG.md` section `## [<version>] - <date>` and
   `corpus/oracle.json` + golden `oracle.version` when needed.
2. **Gate**: `make ci`, `python3 scripts/golden_gate.py`,
   `bash scripts/verify_claims.sh`, `bash scripts/cleanroom_check.sh`,
   `bash scripts/usability_gate.sh`.
3. **Tag**: `git tag -fa <version> -m "Adytum <version>" <commit>` (annotated,
   numeric, no `v`), push `main` and the tag.
4. **Release workflow**: `.github/workflows/release.yml` builds
   Linux/macOS/Windows tarballs + WASM package, runs
   `bash scripts/release_check.sh "$GITHUB_REF_NAME"` on the tag, and
   publishes the GitHub release with `CHANGELOG.md` section text.
5. **Verify**: confirm release assets (`SHA256SUMS` + tarballs) and run the
   clean-clone acceptance (`docs/acceptance.md`).
6. **Rollback**: move the tag with
   `git push --force-with-lease=refs/tags/<version>:<old> origin refs/tags/<version>`
   only before announcement; never rewrite a published tag.

## Branches

- `main` is always releasable; feature branches are squashed.
- Emergency fixes: patch on `main`, tag `X.Y.(Z+1)`, or backport to an LTS
  line per `docs/lts.md`.

## Checksum verification

```sh
bash scripts/verify_sums.sh <dist-dir>   # shasum/sha256sum -c SHA256SUMS
```

`scripts/verify_sums.sh` exits non-zero when any file does not match
`SHA256SUMS` (tamper probe verified). Cryptographic signing (`gpg`/
`minisign`/`cosign`) is not available in the local environment, so release
signing is deferred until a signing tool/key store is provided; the release
pipeline publishes `SHA256SUMS` and this script verifies it.
