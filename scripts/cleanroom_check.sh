#!/usr/bin/env bash
# Copyright-and-provenance gate (C1-C6, docs/provenance.md).
#
# Read-only: exits 0 when the tree is clean, 1 and lists offending files
# otherwise. Run from anywhere; paths resolve against the repository root.
#
# Checks:
#   * LICENSE / THIRD-PARTY.md / docs/provenance.md exist
#   * README.md / README.zh-CN.md carry the no-affiliation notice
#   * first-party sources carry no copyleft or MathWorks copyright headers
#   * no external oracle was used as a golden source (no "Octave 11.3.0",
#     "against GNU Octave", "baseline compatibility reference" in docs)
#   * deny.toml's license allowlist contains no GPL/LGPL/AGPL/BSL/SSPL entry
#   * the workspace has no crate named after a foreign runtime
set -u

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root" || exit 1

status=0
report() {
    printf 'cleanroom: %s\n' "$*" >&2
    status=1
}

# 1. Required files.
for f in LICENSE THIRD-PARTY.md docs/provenance.md deny.toml; do
    [ -f "$f" ] || report "missing required file: $f"
done

# 2. Trademark / no-affiliation notice.
grep -q "not affiliated" README.md || report "README.md lacks the no-affiliation notice"
grep -q "无关联" README.zh-CN.md || report "README.zh-CN.md lacks the no-affiliation notice"

# 3. First-party sources: no copyleft or vendor copyright headers.
cv_headers='Copyright[^A-Za-z0-9_]*MathWorks|GNU General Public License|GNU Lesser General Public License|SPDX-License-Identifier:[[:space:]]*(GPL|LGPL|AGPL)'
if result=$(grep -rnEi "$cv_headers" crates stdlib corpus --include='*.rs' --include='*.m' --include='*.h' 2>/dev/null); then
    printf '%s\n' "$result" >&2
    report "copyleft or MathWorks copyright header in first-party source"
fi

# 4. External oracle traces in documentation and the changelog.
oracle_traces='against GNU Octave|Octave 11\.3\.0|baseline compatibility reference|track T differential testing against'
if result=$(grep -rnEi "$oracle_traces" docs README.md README.zh-CN.md CHANGELOG.md 2>/dev/null); then
    printf '%s\n' "$result" >&2
    report "documentation still cites an external oracle as a golden source"
fi

# 5. License allowlist must reject copyleft / non-permissive licenses.
if ! grep -q '\[licenses\]' deny.toml; then
    report "deny.toml has no [licenses] section"
else
    allow_block=$(awk '/^\[licenses\]/{f=1;next}/^\[/{f=0}f' deny.toml)
    if printf '%s\n' "$allow_block" | grep -qEi '"(A?GPL|LGPL|BSL|SSPL)'; then
        report "deny.toml allowlist permits a copyleft or non-permissive license"
    fi
fi

# 6. No crate or directory named after a foreign runtime.
if [ -d crates ] && find crates -maxdepth 1 -type d | grep -qiE 'octave|scilab|matlab'; then
    report "a workspace crate is named after a foreign runtime"
fi

if [ "$status" -eq 0 ]; then
    echo "cleanroom: 0 problems"
fi
exit "$status"
