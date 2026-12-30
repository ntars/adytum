#!/usr/bin/env bash
# RT-12c: documentation claim checks. Exits 0 when all assertions hold.
set -u
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root" || exit 1
status=0
fail() { printf 'doc_claims_check: %s\n' "$*" >&2; status=1; }

# 1. README preview declaration.
for f in README.md README.zh-CN.md; do
    if [ -f "$f" ]; then
        grep -q '预览\|preview' "$f" || fail "$f missing preview declaration"
    fi
done

# 2. compat.md 18-row ledger.
if [ -f docs/compat.md ]; then
    rows=$(grep -cE '^\| [0-9]+ \|' docs/compat.md || true)
    [ "$rows" -ge 18 ] || fail "docs/compat.md has $rows ledger rows (<18)"
fi

# 3. Forbidden phrases without qualifier (allowlist file may exempt lines).
allow=""
[ -f scripts/doc_claims_allow.txt ] && allow=$(cat scripts/doc_claims_allow.txt)
for f in README.md README.zh-CN.md docs/usability.md docs/faq.md; do
    [ -f "$f" ] || continue
    while IFS= read -r line; do
        case "$line" in
            *"完全兼容"*|*"完全替代"*|*"可直接替代"*|*"生产可用"*|*"MATLAB 兼容"*)
                case "$line" in
                    *"目标"*|*"尚未"*|*"未达"*|*"预览"*|*"不作为"*) ;;
                    *) fail "$f forbidden phrase: $line" ;;
                esac
                ;;
        esac
    done < "$f"
done

# 4. No TODO/占位 in manual trees.
for d in docs/manual docs/zh/manual; do
    if [ -d "$d" ]; then
        if grep -rnE 'TODO|占位' "$d" >/dev/null 2>&1; then
            fail "$d contains TODO/占位"
        fi
    fi
done

# 5. testing.md completion definition v2.
grep -q '完成定义 v2' docs/testing.md || fail "docs/testing.md lacks completion definition v2"
grep -q 'exist>0' docs/testing.md || fail "docs/testing.md lacks exist>0 statement"

# 5b. usability.md PERF_TABLE marker + generator consistency.
if [ -f docs/usability.md ]; then
    grep -q 'PERF_TABLE_BEGIN' docs/usability.md || fail "docs/usability.md lacks PERF_TABLE markers"
    if ! python3 scripts/gen_perf_table.py --check >/dev/null 2>&1; then
        fail "docs/usability.md PERF_TABLE is out of sync with bench/usability_baseline.json"
    fi
fi

# 5c. Manual / quickstart must not use the old table('A',...) dialect.
if grep -rnE "(^|[^A-Za-z0-9_])table\('" docs/manual docs/zh/manual docs/quickstart.md docs/usability.md >/dev/null 2>&1; then
    fail "old table('A',...) dialect found in manual/quickstart/usability"
fi

# 6. acceptance.md 2026-12-30 independent review.
grep -q '2026-12-30 独立复核' docs/acceptance.md || fail "docs/acceptance.md lacks independent review section"
grep -q '作废 MB2 自评' docs/acceptance.md || fail "docs/acceptance.md lacks MB2 void statement"

if [ "$status" -eq 0 ]; then
    echo "doc_claims_check: ok"
fi
exit "$status"
