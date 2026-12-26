#!/usr/bin/env bash
# Verifies that a release tag is consistent with the repository before a
# GitHub Release is published.
#
# Usage: bash scripts/release_check.sh <version>      # e.g. 1.0.0
#        bash scripts/release_check.sh --all          # check workspace version
#
# Checks:
#   * tag name is a clean numeric version (no leading 'v')
#   * the tag exists locally (or on origin) and is annotated
#   * the tag's target commit is contained in origin/main
#   * Cargo.toml workspace version equals the tag
#   * README.md / README.zh-CN.md state the same version
#   * CHANGELOG.md has a matching `## [<version>]` section
#   * scripts/verify_claims.sh and scripts/cleanroom_check.sh pass
set -u

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root" || exit 1

status=0
fail() {
    printf 'release_check: %s\n' "$*" >&2
    status=1
}

version_arg="${1:-}"
if [ "$version_arg" = "--all" ] || [ -z "$version_arg" ]; then
    version_arg=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
fi
[ -n "$version_arg" ] || { echo "release_check: cannot determine version" >&2; exit 2; }

if ! printf '%s' "$version_arg" | grep -qE '^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]*)?$'; then
    echo "release_check: tag '$version_arg' is not a numeric version (no leading 'v' or prefix)" >&2
    exit 2
fi

cargo_version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
[ "$cargo_version" = "$version_arg" ] || fail "Cargo.toml version ($cargo_version) != tag ($version_arg)"

# Tag exists and is annotated. CI tag checkouts do not always create the
# local refs/tags/<tag> ref, so resolve by name and try an explicit fetch.
tag_type=$(git cat-file -t "refs/tags/$version_arg" 2>/dev/null || true)
if [ -z "$tag_type" ]; then
    tag_type=$(git cat-file -t "$version_arg" 2>/dev/null || true)
fi
if [ -z "$tag_type" ]; then
    git fetch -q origin "refs/tags/$version_arg:refs/tags/$version_arg" 2>/dev/null || true
    tag_type=$(git cat-file -t "refs/tags/$version_arg" 2>/dev/null || true)
fi
if [ -z "$tag_type" ]; then
    fail "tag $version_arg does not exist locally"
elif [ "$tag_type" != "tag" ]; then
    fail "tag $version_arg is lightweight, not annotated"
fi

tag_commit=$(git rev-parse -q --verify "$version_arg^{commit}" 2>/dev/null || true)
[ -n "$tag_commit" ] || tag_commit=$(git rev-parse -q --verify "refs/tags/$version_arg^{commit}" 2>/dev/null || true)
[ -n "$tag_commit" ] || fail "cannot resolve tag $version_arg commit"

# Tag target is in origin/main history (when the remote ref is available).
main_ref=""
for candidate in refs/remotes/origin/main origin/main refs/heads/main main; do
    if git rev-parse -q --verify "$candidate" >/dev/null 2>&1; then
        main_ref="$candidate"
        break
    fi
done
if [ -z "$main_ref" ]; then
    git fetch -q origin main:refs/remotes/origin/main 2>/dev/null || true
    if git rev-parse -q --verify refs/remotes/origin/main >/dev/null 2>&1; then
        main_ref="refs/remotes/origin/main"
    fi
fi
if [ -n "$main_ref" ]; then
    if ! git merge-base --is-ancestor "$tag_commit" "$main_ref" 2>/dev/null; then
        fail "tag $version_arg commit is not contained in origin/main"
    fi
fi

# README version claims.
grep -q "Expected output: \`adytum $version_arg\`" README.md \
    || fail "README.md does not state expected version adytum $version_arg"
grep -q "预期输出：\`adytum $version_arg\`" README.zh-CN.md \
    || fail "README.zh-CN.md does not state expected version adytum $version_arg"

# CHANGELOG section.
grep -q "^## \[$version_arg\] " CHANGELOG.md \
    || fail "CHANGELOG.md has no '## [$version_arg]' section"

# Gate scripts.
if [ -f scripts/cleanroom_check.sh ]; then
    bash scripts/cleanroom_check.sh || fail "cleanroom_check.sh failed"
fi
if [ -f scripts/verify_claims.sh ]; then
    bash scripts/verify_claims.sh || fail "verify_claims.sh failed"
fi

if [ "$status" -eq 0 ]; then
    echo "release_check: ok ($version_arg)"
fi
exit "$status"
