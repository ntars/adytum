#!/usr/bin/env bash
# Independent usability probes (RT-11b): 18 probes aligned with checklist
# section 0.0.6. PASS/FAIL is decided from real CLI output of the release
# binary, never from self-reported gates.
#
# Usage:
#   bash scripts/independent_probes.sh [--report] [--ci]
#     --report   print the probe matrix only (always exit 0)
#     --ci       same as default: fail on unlisted failure or stale known-fail
set -u

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT" || exit 2
MANIFEST="$ROOT/scripts/probe_manifest.txt"
KNOWN="$ROOT/scripts/probes_known_fail.txt"
REPORT_ONLY=0
for arg in "$@"; do
  case "$arg" in
    --report) REPORT_ONLY=1 ;;
    --ci) ;;
    -h|--help) echo "usage: $0 [--report|--ci]"; exit 0 ;;
    *) echo "independent_probes: unknown option $arg" >&2; exit 2 ;;
  esac
done

A="$ROOT/target/release/adytum"
if [ ! -x "$A" ]; then
  echo "independent_probes: building release binary..." >&2
  cargo build --release -p adytum-cli >/dev/null 2>&1 || true
fi
if [ ! -x "$A" ]; then
  echo "FAIL independent_probes: $A not found (run: cargo build --release -p adytum-cli)" >&2
  exit 2
fi

TMP="$(mktemp -d "${TMPDIR:-/tmp}/adytum-probes.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

# §1.4: guard the 18-probe main entry against runaway RSS / hung processes.
# Guard stderr is captured and only echoed on failure so the PASS/FAIL matrix
# and known-fail ratchet output are byte-for-byte unchanged on success.
if [ "${ADYTUM_PROBE_GUARDED:-0}" != "1" ] && [ "$REPORT_ONLY" -eq 0 ] \
    && [ -f "$ROOT/scripts/mem_guard.py" ]; then
  env ADYTUM_PROBE_GUARDED=1 python3 "$ROOT/scripts/mem_guard.py" \
    --limit-mb 1024 --timeout 120 --cleanup \
    env ADYTUM_PROBE_GUARDED=1 bash "${BASH_SOURCE[0]}" "$@" 2>"$TMP/guard.log"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    cat "$TMP/guard.log" >&2
  fi
  exit "$rc"
fi

OUT=""
RC=0

run_eval() {
  OUT="$("$A" eval "$1" 2>&1)"
  RC=$?
  return 0
}
run_file() {
  OUT="$("$A" run "$1" 2>&1)"
  RC=$?
  return 0
}
py_eq() {  # py_eq <text> <expected-stripped>
  python3 -c "import sys; sys.exit(0 if sys.argv[1].strip()==sys.argv[2] else 1)" "$1" "$2"
}

probe_P01() {
  run_eval "P=[1 1 0;0 1 1;1 0 1]; A=P*diag([1 2 3])*inv(P); v=sort(real(eig(A))); d=0; for k=1:3, d=max(d,abs(v(k)-k)); end; if d >= 1e-8, error('eig similarity mismatch'); end"
  [ "$RC" -eq 0 ] || return 1
  run_eval "A=reshape(mod((1:6400)*37 + (1:6400).^2, 97), 80, 80) - 48; [V,D]=eig(A); if norm(A*V - V*D, 'fro')/norm(A, 'fro') >= 1e-8, error('eig residual'); end"
  [ "$RC" -eq 0 ] || return 1
  return 0
}

probe_P02() {
  run_eval "r=roots([1 -6 11 -6]); v=sort(real(r)); d=0; for k=1:3, d=max(d,abs(v(k)-k)); end; if d >= 1e-10, error('roots wrong'); end; if max(abs(polyval([1 -6 11 -6], r))) >= 1e-10, error('polyval residual'); end"
  [ "$RC" -eq 0 ]
}

probe_P03() {
  run_eval "A=reshape(mod((1:900)*37 + (1:900).^2, 101), 30, 30)/100; S=sqrtm(A); if norm(S*S - A, 'fro')/norm(A, 'fro') >= 1e-8, error('sqrtm residual'); end"
  [ "$RC" -eq 0 ]
}

probe_P04() {
  run_eval "a=sum([1+2i 3]); b=prod([1i 1i]); if abs(a-(4+2i)) >= 1e-12 || abs(b+1) >= 1e-12, error('complex reduction'); end"
  [ "$RC" -eq 0 ]
}

probe_P05() {
  run_eval "x=reshape(mod((1:32)*7, 13), 32, 1); y=fft(x); if ~isequal(size(y), [32 1]), error('fft shape'); end; if max(abs(ifft(y) - x)) >= 1e-12, error('fft roundtrip'); end"
  [ "$RC" -eq 0 ]
}

probe_P06() {
  printf 's=0;\nfor k=1:1e7\n  s=s+k;\nend\n' > "$TMP/loop.m"
  local t0 t1 out
  t0=$(python3 -c 'import time;print(time.time())')
  "$A" run "$TMP/loop.m" >/dev/null 2>&1 || return 1
  t1=$(python3 -c 'import time;print(time.time())')
  python3 -c "import sys; sys.exit(0 if float(sys.argv[2])-float(sys.argv[1]) < 0.5 else 1)" "$t0" "$t1" || return 1
  printf 'tic; x=fft(reshape(mod((1:16384)*7,13),16384,1)); t=toc; disp(t)\n' > "$TMP/fft16k.m"
  out="$("$A" run "$TMP/fft16k.m" 2>&1)" || return 1
  python3 -c "import sys,re
m=re.findall(r'[0-9.]+(?:e[-+][0-9]+)?', sys.argv[1])
ok=False
for s in m:
    try:
        if float(s) < 0.1: ok=True
    except Exception: pass
sys.exit(0 if ok else 1)" "$out"
}

probe_P07() {
  cat > "$TMP/Counter.m" <<'M'
classdef Counter < handle
  properties
    count double = 0
  end
end
M
  cat > "$TMP/Point.m" <<'M'
classdef Point
  properties
    x
    y
  end
  methods
    function obj = Point(x, y)
      obj.x = x;
      obj.y = y;
    end
  end
end
M
  cat > "$TMP/Point3.m" <<'M'
classdef Point3 < Point
  properties
    z
  end
  methods
    function obj = Point3(x, y, z)
      obj@Point(x, y);
      obj.z = z;
    end
  end
end
M
  cat > "$TMP/Pair.m" <<'M'
classdef Pair
  properties
    a
    b
  end
  methods
    function obj = Pair(a, b)
      obj.a = a;
      obj.b = b;
    end
    function [m, i] = max2(obj, x, y)
      if x >= y
        m = x; i = 1;
      else
        m = y; i = 2;
      end
    end
  end
end
M
  cat > "$TMP/oop.m" <<M
addpath('$TMP');
h = Counter();
if ~isequal(h.count, 0), error('handle default property'); end
p = Point3(1, 2, 3);
if p.x ~= 1 || p.z ~= 3, error('superclass constructor'); end
q = Pair(1, 2);
[m, i] = q.max2(7, 3);
if m ~= 7 || i ~= 1, error('multi-output method'); end
M
  run_file "$TMP/oop.m"
  [ "$RC" -eq 0 ]
}

probe_P08() {
  run_eval "if ~strcmp(class(days(10)), 'duration'), error('days class'); end; d=datetime('2026-12-30'); d2=d+days(10); if ~strcmp(class(d2), 'datetime'), error('datetime+days'); end; x=d2-d; if ~strcmp(class(x), 'duration'), error('datetime diff'); end; if abs(days(x) - 10) > 1e-12, error('duration value'); end; if ~strcmp(class(datetime('2026-12-30')), 'datetime'), error('datetime class'); end"
  [ "$RC" -eq 0 ]
}

probe_P09() {
  run_eval "T=table([1;2],[3;4]); if height(T) ~= 2, error('table position ctor'); end; if ~ismember('Var1', T.Properties.VariableNames), error('T.Properties'); end; disp(T)"
  [ "$RC" -eq 0 ] || return 1
  echo "$OUT" | grep -q "Var1" || return 1
  run_eval "s=struct('age', 3); S=struct2table(s); if ~isequal(S.age, 3), error('struct2table'); end"
  [ "$RC" -eq 0 ]
}

probe_P10() {
  run_eval "if ~isKey(containers.Map({'a','b'},{1,2}), 'b'), error('Map isKey'); end; s=regexp('key=abc123','key=(?<k>[a-z]+)','names'); if ~strcmp(s.k, 'abc'), error('regexp names'); end; if abs(eval('2+3') - 5) > 1e-12, error('eval'); end; if abs(mean([1 NaN 3], 'omitnan') - 2) > 1e-12, error('omitnan'); end; c=sort({'bob','alice'}); if ~strcmp(c{1}, 'alice'), error('sort cellstr'); end; if ~strcmp(pad('7', 3, 'left', '0'), '007'), error('pad'); end; if ~strcmp(strcat('a', {'b'}, 'c'), 'abc'), error('strcat cell'); end; t={'a','b'}'; if ~strcmp(t{1}, 'a'), error('cell transpose'); end"
  [ "$RC" -eq 0 ]
}

probe_P11() {
  run_eval "r=fzero(@(x) x^2-2, 1); if abs(r - sqrt(2)) > 1e-6, error('fzero'); end; s=fsolve(@(x) [x(1)^2+x(2)^2-1; x(1)-x(2)], [1 1]); if max(abs(s - [1/sqrt(2); 1/sqrt(2)])) > 1e-6, error('fsolve'); end; x=fminsearch(@(x) 100*(x(2)-x(1)^2)^2 + (1-x(1))^2, [-1.2 1]); if max(abs(x(:) - [1;1])) > 1e-4, error('fminsearch'); end; y=linprog([-1;-1], [1 1], 1, [], [], [0;0], [1;1]); if abs(sum(y) - 1) > 1e-6, error('linprog'); end; pv=anova1([1 2 3 4 5 6], [1 1 2 2 3 3]); if ~(pv >= 0 && pv <= 1), error('anova1'); end"
  [ "$RC" -eq 0 ]
}

probe_P12() {
  [ -f "$ROOT/scripts/plot_pixel_checks.sh" ] || return 1
  [ -f "$ROOT/scripts/png_probe.py" ] || return 1
  bash "$ROOT/scripts/plot_pixel_checks.sh" >/dev/null 2>&1
}

probe_P13() {
  run_eval "disp('before'); error('boom')"
  [ "$RC" -ne 0 ] || return 1
  echo "$OUT" | grep -q "before" || return 1
  run_eval "disp(1234567)"
  echo "$OUT" | grep -q "1234567" || return 1
  run_eval "disp(999999)"
  echo "$OUT" | grep -q "999999" || return 1
  run_eval "warning('my:id','watch out')"
  echo "$OUT" | grep -q "watch out"
}

probe_P14() {
  local fn lines
  for fn in sin plot mean eig; do
    lines="$("$A" help "$fn" 2>&1 | wc -l | tr -d ' ')"
    [ "$lines" -ge 3 ] || return 1
  done
  return 0
}

probe_P15() {
  run_eval "names={'optimset','set','fplot','system','integral2','bessely','isprop','lastwarn','groupcounts'}; miss=0; for k=1:numel(names), if exist(names{k}) == 0, miss=miss+1; end; end; disp(miss)"
  [ "$RC" -eq 0 ] || return 1
  py_eq "$OUT" "0"
}

probe_P16() {
  [ -f "$ROOT/corpus/analytic_required.txt" ] || return 1
  grep -qE 'eig|roots|sqrtm' "$ROOT/corpus/analytic_required.txt" || return 1
  grep -q 'diag(\[1 2 3\])' "$ROOT/corpus/cases/linalg/25_eig_general.m" 2>/dev/null || return 1
  python3 "$ROOT/scripts/golden_gate.py" --allow-diff 2>&1 | grep -q "analytic ratio:" || return 1
  return 0
}

probe_P17() {
  local gate="$ROOT/scripts/usability_gate.sh"
  [ -f "$gate" ] || return 1
  if grep -qE "table\(['\"]A['\"]" "$gate"; then return 1; fi
  grep -q 'table(\[1;2\]' "$gate" || return 1
  return 0
}

probe_P18() {
  printf 'figure; plot(1:5);\n' > "$TMP/headless.m"
  "$A" run "$TMP/headless.m" >/dev/null 2>&1 || return 1
  run_eval "parfor i=1:3, disp(i); end"
  [ "$RC" -eq 0 ] || return 1
  echo "$OUT" | grep -q "1" || return 1
  echo "$OUT" | grep -q "2" || return 1
  echo "$OUT" | grep -q "3" || return 1
  grep -q "parfor" "$ROOT/docs/compat.md" || return 1
  return 0
}

# ---- manifest validation ----
IDS=()
NAMES=()
while IFS='|' read -r id name _detail; do
  [ -z "${id:-}" ] && continue
  case "$id" in \#*) continue ;; esac
  IDS+=("$id")
  NAMES+=("$name")
done < "$MANIFEST"
if [ "${#IDS[@]}" -ne 18 ]; then
  echo "FAIL independent_probes: manifest 数量 ≠ 18 (found ${#IDS[@]})" >&2
  exit 1
fi
for n in $(seq -w 1 18); do
  found=0
  for id in "${IDS[@]}"; do
    [ "$id" = "P$n" ] && found=1
  done
  if [ "$found" -ne 1 ]; then
    echo "FAIL independent_probes: manifest missing P$n" >&2
    exit 1
  fi
done

# ---- run probes ----
declare -a RESULTS
for i in "${!IDS[@]}"; do
  id="${IDS[$i]}"
  if "probe_$id"; then
    RESULTS[$i]="PASS"
  else
    RESULTS[$i]="FAIL"
  fi
done

# ---- known-fail ratchet ----
KNOWN_LIST=""
if [ -f "$KNOWN" ]; then
  KNOWN_LIST="$(grep -vE '^\s*(#|$)' "$KNOWN" | tr -d ' \r')"
fi
in_known() { echo "$KNOWN_LIST" | grep -qx "$1"; }

printf '%-4s %-6s %s\n' "ID" "STATE" "PROBE"
bad=0
for i in "${!IDS[@]}"; do
  id="${IDS[$i]}"
  st="${RESULTS[$i]}"
  printf '%-4s %-6s %s\n' "$id" "$st" "${NAMES[$i]}"
  if [ "$REPORT_ONLY" -eq 1 ]; then
    continue
  fi
  if [ "$st" = "FAIL" ] && ! in_known "$id"; then
    echo "FAIL unlisted probe failure: $id (fix it or add to scripts/probes_known_fail.txt)" >&2
    bad=1
  fi
  if [ "$st" = "PASS" ] && in_known "$id"; then
    echo "FAIL stale known-fail entry: $id now PASSES — 从 known_fail 删除该条" >&2
    bad=1
  fi
done
if [ "$REPORT_ONLY" -eq 1 ]; then
  echo "independent_probes: report only (no ratchet evaluation)"
  exit 0
fi
if [ "$bad" -ne 0 ]; then
  exit 1
fi
echo "independent_probes: 18 probes OK against known_fail ratchet"
exit 0
