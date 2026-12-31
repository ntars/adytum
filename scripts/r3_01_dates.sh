#!/usr/bin/env bash
# R3-01 assertions: datetime numeric constructor, datestr formats, datevec.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
bin="${1:-target/debug/adytum}"
norm() { printf "%s" "$1" | tr -s " " | sed "s/^ //; s/ $//"; }
[ -x "$bin" ] || bin="target/release/adytum"
[ -x "$bin" ] || { echo "r3_01_dates: no adytum binary" >&2; exit 2; }

out=$("$bin" eval "d=datetime(2026,12,31); disp([d.Year d.Month d.Day])")
[ "$(norm "$out")" = "2026 12 31" ] || { echo "FAIL datetime(2026,12,31): $out"; exit 1; }

out=$("$bin" eval "d=datetime(2026,12,31,10,20,30); disp([d.Hour d.Minute d.Second])")
[ "$(norm "$out")" = "10 20 30" ] || { echo "FAIL time components: $out"; exit 1; }

out=$("$bin" eval "disp(datestr(datetime('2026-12-31')))")
[ "$(norm "$out")" = "31-Dec-2026 00:00:00" ] || { echo "FAIL datestr default: $out"; exit 1; }

out=$("$bin" eval "disp(datestr(datetime('2026-12-31'),'yyyy-mm-dd'))")
[ "$out" = "2026-12-31" ] || { echo "FAIL datestr fmt: $out"; exit 1; }

out=$("$bin" eval "disp(datestr(datetime(2026,7,5,14,3,9),'dddd mmm dd, yyyy HH:MM:SS'))")
[ "$(norm "$out")" = "Sunday Jul 05, 2026 14:03:09" ] || { echo "FAIL datestr full: $out"; exit 1; }

out=$("$bin" eval "v=datevec(datetime(2026,12,31,1,2,3)); disp(v(1:6))")
[ "$(norm "$out")" = "2026 12 31 1 2 3" ] || { echo "FAIL datevec: $out"; exit 1; }

out=$("$bin" eval "d=datetime(738000); disp(datenum(d))")
python3 - "$out" <<'PY'
import sys
try:
    v = float(sys.argv[1])
except Exception:
    print("FAIL datetime(datenum) roundtrip:", sys.argv[1]); sys.exit(1)
if abs(v - 738000.0) > 1e-6:
    print("FAIL datetime(datenum) roundtrip:", v); sys.exit(1)
PY

echo "r3_01_dates: ok"
