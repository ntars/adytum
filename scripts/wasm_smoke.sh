#!/usr/bin/env bash
# Headless browser smoke test for examples/wasm/index.html (real WASM REPL).
set -euo pipefail
cd "$(dirname "$0")/.."
if [ ! -f examples/wasm/pkg/adytum_wasm.js ]; then
  ./scripts/build_wasm.sh
fi
PORT=18765
python3 -m http.server "$PORT" --directory examples/wasm >/dev/null 2>&1 &
SERVER=$!
trap 'kill $SERVER 2>/dev/null || true' EXIT
sleep 1
CHROME="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
if [ ! -x "$CHROME" ]; then
  CHROME="$(command -v chromium || command -v google-chrome || true)"
fi
if [ -z "$CHROME" ]; then
  echo "wasm smoke: no headless browser found" >&2
  exit 1
fi
DOM=$("$CHROME" --headless --no-sandbox --disable-gpu --virtual-time-budget=20000 \
  --dump-dom "http://127.0.0.1:$PORT/index.html?smoke=1" 2>/dev/null)
echo "$DOM" | grep -q 'data-smoke="ok"' || {
  echo "wasm smoke: FAILED" >&2
  echo "$DOM" | grep -E "data-smoke|FAIL|status" | head -10 >&2
  exit 1
}
echo "wasm smoke: all checks passed (headless Chromium)"
