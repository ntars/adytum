#!/usr/bin/env bash
# R4 blind-test regression assertions (73 defects: P/S/E/D waves).
# Usage: bash scripts/r4_regression.sh [path-to-adytum]
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
bin="${1:-target/release/adytum}"
[ -x "$bin" ] || bin="target/debug/adytum"
[ -x "$bin" ] || { echo "r4_regression: no adytum binary" >&2; exit 2; }
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fails=0
pass=0
check() { # check <id> <expected> <actual>
  local id="$1" exp="$2" got="$3"
  if [ "$exp" = "$got" ]; then
    pass=$((pass + 1))
  else
    echo "FAIL $id: expected [$exp] got [$got]" >&2
    fails=$((fails + 1))
  fi
}
ev() { "$bin" eval "$1" 2>&1; }
runfile() { "$bin" run "$1" 2>&1; }

# ---------------- P wave ----------------
cat > "$tmp/p01.m" <<'M'
switch 1
  otherwise
    x = 1;
end
for i = 1:3
  if i == 2
    break;
  end
end
fprintf('done\n');
M
check P01 "done" "$(runfile "$tmp/p01.m")"
out=$(timeout 15 "$bin" eval "fprintf('v=%.6f\n', integral(@(x) exp(-x),0,Inf));" 2>&1)
check P02 "v=1.000000" "$out"
out=$(timeout 15 "$bin" eval "fprintf('v=%.5f\n', integral(@(x) exp(-x.^2),-Inf,Inf));" 2>&1)
check E17 "v=1.77245" "$out"

# ---------------- S wave ----------------
out=$(ev "a=false; r=7; r = a && true; fprintf('r=%d\n', r);")
check S01 "r=0" "$out"

echo "r4_regression: $pass passed, $fails failed"
[ "$fails" -eq 0 ]
