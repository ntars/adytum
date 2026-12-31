#!/usr/bin/env bash
# Verifies that the numbers and status claims in README / docs match the
# repository and the built CLI. Read-only; exits 0 when consistent, 1 with a
# list of mismatches otherwise.
#
# Usage: bash scripts/verify_claims.sh
set -u

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root" || exit 1

status=0
fail() {
    printf 'verify_claims: %s\n' "$*" >&2
    status=1
}

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
[ -n "$version" ] || fail "cannot read workspace.package.version from Cargo.toml"

# Versioning policy (MB-10 / docs/versioning.md): semver X.Y.Z, no 'v' prefix.
if [ -n "$version" ] && ! printf '%s' "$version" | grep -qE '^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$'; then
    fail "Cargo.toml version '$version' is not semver X.Y.Z without a 'v' prefix"
fi

# CHANGELOG must carry an [Unreleased] section; BREAKING requires a major version.
if ! grep -q '^## \[Unreleased\]' CHANGELOG.md; then
    fail "CHANGELOG.md has no [Unreleased] section"
fi
if grep -q 'BREAKING' CHANGELOG.md; then
    case "$version" in
        *.0.0) ;;
        *) fail "CHANGELOG.md has BREAKING marker but version '$version' is not a major release (X.0.0)" ;;
    esac
fi

# Crate count: workspace members vs docs/architecture.md table rows vs README.
members=$(awk '/^members = \[/{f=1;next}/^\]/{f=0}f' Cargo.toml | grep -c '"crates/')
arch_rows=$(grep -c '^| `adytum-' docs/architecture.md)
readme_crates=$(grep -oE '[0-9]+ workspace crates' README.md | grep -oE '^[0-9]+' | head -1)
[ "$members" = "$arch_rows" ] || fail "workspace members ($members) != architecture table rows ($arch_rows)"
if [ -n "$readme_crates" ] && [ "$readme_crates" != "$members" ]; then
    fail "README says $readme_crates workspace crates, Cargo.toml has $members"
fi

# Smoke suite count: run the built CLI when present, else parse bench/README.md.
bin=""
for candidate in target/release/adytum target/debug/adytum; do
    if [ -x "$candidate" ]; then bin="$candidate"; break; fi
done
if [ -n "$bin" ]; then
    reported=$("$bin" --version 2>/dev/null | awk '{print $2}')
    [ "$reported" = "$version" ] || fail "binary --version reports '$reported', Cargo.toml has '$version'"
    smoke=$("$bin" bench --suite smoke --json 2>/dev/null)
    if [ -n "$smoke" ]; then
        cases_total=$(printf '%s' "$smoke" | python3 -c 'import json,sys
d = json.load(sys.stdin)
m = {x["name"]: x["value"] for x in d.get("metrics", [])}
print(int(m.get("cases_total", 0)))' 2>/dev/null)
        readme_smoke=$(grep -oE '[0-9]+ / [0-9]+' README.md | head -1 | tr -d ' ')
        if [ -n "$readme_smoke" ] && [ -n "$cases_total" ]; then
            declared=$(printf '%s' "$readme_smoke" | cut -d/ -f2)
            [ "$declared" = "$cases_total" ] || fail "README smoke count $readme_smoke != bench cases_total $cases_total"
        fi
    fi
fi

# Golden count: actual JSON files vs numbers stated in docs.
goldens=$(find corpus/golden -name '*.json' | wc -l | tr -d ' ')
gate_claim=$(grep -oE '[0-9]+ goldens' docs/acceptance.md | head -1 | grep -oE '^[0-9]+')
if [ -n "$gate_claim" ] && [ "$gate_claim" != "$goldens" ]; then
    fail "docs/acceptance.md claims $gate_claim goldens; corpus/golden has $goldens"
fi
comp_claim=$(grep -oE '[0-9]+ cases' docs/competitive.md | head -1 | grep -oE '^[0-9]+')
if [ -n "$comp_claim" ] && [ "$comp_claim" != "$goldens" ]; then
    fail "docs/competitive.md claims $comp_claim cases; corpus/golden has $goldens"
fi

# Sum of per-suite counts in docs/testing.md must equal the golden count.
suite_sum=$(grep 'Track T suites' -A2 docs/testing.md | grep -oE '\([0-9]+\)' | tr -d '()' | paste -sd+ - | bc 2>/dev/null || true)
if [ -n "$suite_sum" ] && [ "$suite_sum" != "$goldens" ]; then
    fail "docs/testing.md per-suite counts sum to $suite_sum; corpus/golden has $goldens"
fi

# Suite count: per-suite entries listed in docs/testing.md must equal the
# real suites (directories under corpus/cases plus the formats suite).
suite_dirs=$(find corpus/cases -mindepth 1 -maxdepth 1 -type d | wc -l | tr -d ' ')
actual_suites=$((suite_dirs + 2))
listed_suites=$(grep 'Track T suites' -A2 docs/testing.md | grep -oE '`[a-z0-9]+` \([0-9]+\)' | wc -l | tr -d ' ')
if [ -n "$listed_suites" ] && [ "$listed_suites" != "$actual_suites" ]; then
    fail "docs/testing.md lists $listed_suites suites; corpus has $actual_suites"
fi

# Documentation must not carry stale claims.
if grep -rniE "GNU Octave 11\.3\.0|not yet enforced|not enforced\.|do not share the parent workspace" docs README.md README.zh-CN.md CHANGELOG.md 2>/dev/null; then
    fail "stale out-of-date claim found in docs"
fi
if grep -nE '^## \[1\.0\.0-(rc|alpha)' CHANGELOG.md >/dev/null 2>&1; then
    fail "CHANGELOG.md still has pre-release sections"
fi
if grep -qi 'octave' CHANGELOG.md; then
    fail "CHANGELOG.md mentions Octave (use neutral wording)"
fi

# Error dictionary (MB-04): docs/errors.md must cover >= 30 codes.
if [ -f docs/errors.md ]; then
    error_rows=$(grep -c '^| `' docs/errors.md || true)
    [ "$error_rows" -ge 30 ] || fail "docs/errors.md has $error_rows codes (<30)"
    for code in A101 A102 A103 A104 A201 A202 A203 A204 A205 A206 A207 A208 A209; do
        grep -q "$code" docs/errors.md || fail "docs/errors.md missing syntax code $code"
    done
    ae_rows=$(grep -cE '^\| `?[AE][0-9]{3}`? ' docs/errors.md || true)
    [ "$ae_rows" -ge 40 ] || fail "docs/errors.md has $ae_rows A/E code rows (<40)"
    src_codes=$(grep -rhoE 'Adytum:[A-Za-z0-9_]+' crates stdlib 2>/dev/null | sort -u)
    for c in $src_codes; do
        grep -qF "$c" docs/errors.md || fail "docs/errors.md missing source code $c"
    done
else
    fail "docs/errors.md missing"
fi

# Coverage matrix (MB-01): >= 500 rows and >= 400 implemented.
if [ -f docs/coverage-matrix.md ]; then
    cm_rows=$(grep -c '^| `' docs/coverage-matrix.md || true)
    [ "$cm_rows" -ge 800 ] || fail "docs/coverage-matrix.md has $cm_rows rows (<800)"
    cm_have=$(grep -c '| 有 |' docs/coverage-matrix.md || true)
    [ "$cm_have" -ge 400 ] || fail "docs/coverage-matrix.md has $cm_have implemented rows (<400)"
fi

# RT-10a: API matrix / gap ledger consistency (matrix 有 => exist>0 + corpus
# usage; matrix 无 => compat N list or 待补 marker; api-gap gap count fresh).
if [ -f scripts/api_gap.py ]; then
    if ! python3 scripts/api_gap.py --check >/dev/null 2>&1; then
        fail "scripts/api_gap.py --check failed (coverage-matrix / api-gap.md out of sync)"
    fi
    grep -q 'P-class gaps' docs/api-gap.md || fail "docs/api-gap.md lacks the P-class gap count"
fi

if [ -f scripts/test_counts.py ]; then
    if ! python3 scripts/test_counts.py >/dev/null 2>&1; then
        fail "docs/testing.md test count snapshot is out of sync; run the count"
    fi
fi

if [ -f scripts/gen_builtins_doc.py ]; then
    if ! python3 scripts/gen_builtins_doc.py --check >/dev/null 2>&1; then
        fail "docs/builtins.md builtin table is stale; run python3 scripts/gen_builtins_doc.py"
    fi
fi

if [ -f scripts/gen_api_docs.py ]; then
    if ! python3 scripts/gen_api_docs.py --check >/dev/null 2>&1; then
        fail "docs/api-reference.md is stale; run python3 scripts/gen_api_docs.py"
    fi
fi

# RT-11c: usability gate standard syntax, probe manifest and CI wiring.
if [ -f scripts/usability_gate.sh ] && grep -qE "table\(['\"]A['\"]" scripts/usability_gate.sh; then
    fail "scripts/usability_gate.sh uses Adytum-only dialect table('A', ...)"
fi
if [ -f scripts/probe_manifest.txt ]; then
    pm_lines=$(grep -cvE '^[[:space:]]*(#|$)' scripts/probe_manifest.txt || true)
    [ "$pm_lines" -eq 18 ] || fail "scripts/probe_manifest.txt has $pm_lines lines; expected 18"
    for n in $(seq -w 1 18); do
        grep -q "^P$n|" scripts/probe_manifest.txt || fail "scripts/probe_manifest.txt missing P$n"
    done
else
    fail "scripts/probe_manifest.txt missing"
fi
if [ -f Makefile ]; then
    ci_line=$(grep -E '^ci:' Makefile | head -1)
    case "$ci_line" in
        *probes*) ;;
        *) fail "Makefile ci: target does not include probes" ;;
    esac
    case "$ci_line" in
        *usability_gate*) ;;
        *) fail "Makefile ci: target does not include usability_gate.sh" ;;
    esac
fi
if [ -f .github/workflows/ci.yml ]; then
    grep -q 'independent_probes.sh --ci' .github/workflows/ci.yml || fail ".github/workflows/ci.yml lacks independent_probes.sh --ci"
    if ! python3 - <<'PYCI'
import re, sys
lines = open('.github/workflows/ci.yml').read().splitlines()
idx = [i for i, l in enumerate(lines) if 'independent_probes.sh --ci' in l]
if not idx:
    sys.exit(1)
ok = True
for i in idx:
    start = i
    while start > 0 and not re.match(r'^\s*- ', lines[start]):
        start -= 1
    indent = len(lines[start]) - len(lines[start].lstrip())
    end = i + 1
    while end < len(lines):
        l = lines[end]
        if l.strip() and (len(l) - len(l.lstrip())) <= indent and l.lstrip().startswith('- '):
            break
        end += 1
    block = lines[start:end]
    if any(re.search(r'^\s*if:', l) for l in block):
        ok = False
    if any('continue-on-error' in l for l in block):
        ok = False
sys.exit(0 if ok else 1)
PYCI
    then
        fail "CI probes step must not be skipped (if:) or allowed to fail (continue-on-error)"
    fi
fi
if [ -f docs/testing.md ] && ! grep -q 'independent_probes' docs/testing.md; then
    fail "docs/testing.md does not document the independent probes / gate relation"
fi

# RT-11d: completion definition v2 and independent review record must stay.
if [ -f docs/testing.md ]; then
    grep -q '完成定义 v2' docs/testing.md || fail "docs/testing.md lacks the completion definition v2 section"
    grep -q 'exist>0' docs/testing.md || fail "docs/testing.md lacks the 'exist>0 is not completion' statement"
fi
if [ -f docs/acceptance.md ]; then
    grep -q '2026-12-30 独立复核' docs/acceptance.md || fail "docs/acceptance.md lacks the 2026-12-30 independent review section"
    grep -q '作废 MB2 自评' docs/acceptance.md || fail "docs/acceptance.md lacks the MB2 self-evaluation void statement"
fi

if [ -f scripts/doc_claims_check.sh ]; then
    if ! bash scripts/doc_claims_check.sh >/dev/null 2>&1; then
        fail "scripts/doc_claims_check.sh failed"
    fi
fi
if [ -f .github/workflows/ci.yml ]; then
    grep -q 'doc_claims_check.sh' .github/workflows/ci.yml || fail ".github/workflows/ci.yml lacks doc_claims_check.sh"
else
    # CI workflow may be absent; verify_claims does not require it in this env.
    :
fi

# RT-10d: every N-class coverage-matrix name must be listed in docs/compat.md.
if [ -f docs/coverage-matrix.md ] && [ -f docs/compat.md ]; then
    while IFS= read -r _nname; do
        [ -n "$_nname" ] || continue
        grep -qF "$_nname" docs/compat.md || fail "coverage-matrix N-class '$_nname' not found in docs/compat.md"
    done < <(sed -n 's/^| `\([^`]*\)` | 不支持（见 compat#unsupported） |.*/\1/p' docs/coverage-matrix.md)
fi

# R3-10: CLI/help wording must not claim MATLAB compatibility.
if grep -rnE "MATLAB[-]compatible" crates stdlib docs README.md README.zh-CN.md scripts 2>/dev/null | grep -q .; then
    fail "found disallowed MATLAB compatibility wording (use 'aligned with MATLAB observable behavior')"
fi

# RT-08c1: no unqualified parallel-execution claims for parfor.
if grep -rniE '并行执行|parallel execution' README.md README.zh-CN.md docs/usability.md docs/faq.md docs/compat.md docs/migration.md docs/quickstart.md docs/manual docs/zh/manual 2>/dev/null | grep -viE '不|not|顺序|sequential|无|非|no ' ; then
    fail "docs/README claim parallel execution without a negation (parfor is sequential; ADR 0017)"
fi

if [ "$status" -eq 0 ]; then
    echo "verify_claims: consistent (version $version, $members crates, $goldens goldens)"
fi
exit "$status"
