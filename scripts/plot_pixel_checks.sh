#!/usr/bin/env bash
# RT-07g: pixel-level plot rendering checks (PNG / PDF / SVG).
# Generates fixtures with the adytum binary and asserts on pixels via
# scripts/png_probe.py. Exits non-zero on the first failed assertion.
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BIN="${ADYTUM_BIN:-}"
if [ -z "$BIN" ]; then
  if [ -x "$ROOT/target/release/adytum" ]; then BIN="$ROOT/target/release/adytum"
  elif [ -x "$ROOT/target/debug/adytum" ]; then BIN="$ROOT/target/debug/adytum"
  else echo "plot_pixel_checks: adytum binary not found" >&2; exit 1; fi
fi
PROBE="$ROOT/scripts/png_probe.py"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
fail() { echo "plot_pixel_checks FAIL: $*" >&2; exit 1; }
run_m() { "$BIN" eval "$1" >/dev/null 2>&1 || fail "eval error: $1"; }
py() { python3 "$PROBE" "$@"; }

# 1. title ink + non-empty vs empty title differ
run_m "figure; plot([1 2 3],[1 2 1]); title('TITLE TEXT'); saveas(gcf,'$TMP/t1.png');"
run_m "figure; plot([1 2 3],[1 2 1]); saveas(gcf,'$TMP/t0.png');"
n=$(py nonwhite "$TMP/t1.png" 150 2 490 34)
[ "$n" -gt 30 ] || fail "title ink too small ($n)"
d=$(py diff-region "$TMP/t0.png" "$TMP/t1.png" 150 2 490 34)
[ "$d" -gt 20 ] || fail "title diff too small ($d)"

# 2. CJK title renders ink (differs from ASCII title)
run_m "figure; plot([1 2 3],[1 2 1]); title('正弦曲线'); saveas(gcf,'$TMP/cjk.png');"
d=$(py diff-region "$TMP/t1.png" "$TMP/cjk.png" 150 2 490 34)
[ "$d" -gt 20 ] || fail "CJK title pixels should differ ($d)"
n=$(py nonwhite "$TMP/cjk.png" 200 2 440 34)
[ "$n" -gt 20 ] || fail "CJK title ink too small ($n)"

# 3. imagesc cell colour matches the adytum LUT (magic(4) top-left = 16 -> lut[63])
run_m "figure; imagesc(magic(4)); saveas(gcf,'$TMP/hm.png');"
c=$(py cell-color "$TMP/hm.png" 0 0 4 4 64 36 624 432)
[ "$c" = "201 42 42" ] || fail "imagesc cell colour $c != 201 42 42"

# 4. dashed line leaves gaps and paints red pixels
run_m "figure; plot([1 20],[5 5],'r--'); saveas(gcf,'$TMP/dash.png');"
g=$(py row-gaps "$TMP/dash.png" 234 64 624)
[ "$g" -ge 5 ] || fail "dashed line gaps too few ($g)"
rc=$(py red-count "$TMP/dash.png")
[ "$rc" -gt 50 ] || fail "red pixel count too low ($rc)"

# 5. LineWidth 3 ink > 1.5x LineWidth 1 ink
run_m "figure; plot([1 10],[1 10],'b','LineWidth',1); saveas(gcf,'$TMP/w1.png');"
run_m "figure; plot([1 10],[1 10],'b','LineWidth',3); saveas(gcf,'$TMP/w3.png');"
i1=$(py nonwhite "$TMP/w1.png" 0 0 640 480)
i3=$(py nonwhite "$TMP/w3.png" 0 0 640 480)
[ "$((i3 * 2))" -gt "$((i1 * 3))" ] || fail "LineWidth 3 ink $i3 not >1.5x LineWidth 1 ink $i1"

# 6. red-heavy plot: red-count and share
run_m "figure; plot([1 2 3],[1 2 3],'r','LineWidth',3); saveas(gcf,'$TMP/red.png');"
rc=$(py red-count "$TMP/red.png")
[ "$rc" -gt 50 ] || fail "red plot red-count too low ($rc)"

# 7. PDF: no '??', vector outline operators (c/m paths)
run_m "figure; plot([1 2],[1 2]); title('正弦 Demo'); saveas(gcf,'$TMP/out.pdf');"
run_m "figure; plot([1 2],[1 2]); title('Demo'); saveas(gcf,'$TMP/ascii.pdf');"
python3 - "$TMP/out.pdf" "$TMP/ascii.pdf" << 'PYEOF' || exit 1
import sys
d = open(sys.argv[1], "rb").read()
if b"??" in d:
    print("plot_pixel_checks FAIL: PDF contains ??", file=sys.stderr); sys.exit(1)
if d.count(b" c\n") <= 10:
    print("plot_pixel_checks FAIL: PDF lacks outline curves", file=sys.stderr); sys.exit(1)
if "正弦".encode("utf-8") in d:
    print("plot_pixel_checks FAIL: CJK text still stored as text", file=sys.stderr); sys.exit(1)
a = open(sys.argv[2], "rb").read()
if b"BT /F1" not in a:
    print("plot_pixel_checks FAIL: ASCII PDF lacks BT /F1 text operator", file=sys.stderr); sys.exit(1)
PYEOF

# 8. SVG keeps <text> and CJK text with font-family
run_m "figure; plot([1 2],[1 2]); title('正弦'); saveas(gcf,'$TMP/out.svg');"
grep -q "<text" "$TMP/out.svg" || fail "SVG lacks <text>"
grep -q "正弦" "$TMP/out.svg" || fail "SVG lacks CJK title"
grep -q 'font-family="Adytum Sans' "$TMP/out.svg" || fail "SVG lacks CJK font-family"

echo "plot_pixel_checks: all checks passed"
