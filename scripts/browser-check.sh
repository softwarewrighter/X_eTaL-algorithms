#!/usr/bin/env bash
# Load a built page (pages/<page>/, default processes) in headless Chrome,
# served as GitHub Pages serves it (under /X_eTaL-algorithms/), let its
# WebAssembly run X_eTaL, and check that every line of its list
# (site/browser/<page>.txt: text the page shows only once X_eTaL has
# run) is in the rendered DOM.
# With XETAL_PAGES_URL set (https://softwarewrighter.github.io/X_eTaL-algorithms)
# the live site is loaded instead of pages/ (scripts/check-live.sh).
#   scripts/browser-check.sh [page]
set -euo pipefail
# A failing command is named, never a silent exit (set -e alone says nothing).
trap 'echo "browser-check: FAIL: line $LINENO: $BASH_COMMAND (exit $?)" >&2' ERR
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
page="${1:-processes}"
chrome="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"
[ -x "$chrome" ] || { echo "browser-check: no Chrome at $chrome (set CHROME)" >&2; exit 1; }
live="${XETAL_PAGES_URL:-}"
tmp="$(mktemp -d)"; server=""
cleanup() { [ -z "$server" ] || { kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true; }; rm -rf "$tmp"; }
trap cleanup EXIT
if [ -n "$live" ]; then
  url="${live%/}/$page/"
else
  [ -f "$root/pages/$page/index.html" ] || { echo "browser-check: no pages/$page (just pages)" >&2; exit 1; }
  mkdir -p "$tmp/site"; ln -s "$root/pages" "$tmp/site/X_eTaL-algorithms"
  port="$(uv run --no-project python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')"
  uv run --no-project python3 -m http.server "$port" --bind 127.0.0.1 --directory "$tmp/site" >/dev/null 2>&1 &
  server=$!
  for _ in $(seq 1 50); do curl -s -o /dev/null "http://127.0.0.1:$port/" && break; sleep 0.1; done
  url="http://127.0.0.1:$port/X_eTaL-algorithms/$page/"
fi
[ -z "${DUMP:-}" ] || trap 'cp "$tmp/dom" "$DUMP"; cleanup' EXIT
"$chrome" --headless=new --disable-gpu --no-first-run --no-default-browser-check \
  --user-data-dir="$tmp/profile" --virtual-time-budget=8000 --dump-dom "$url" >"$tmp/dom" 2>/dev/null
fail=0
while IFS= read -r want; do
  [ -n "$want" ] || continue
  grep -qF -- "$want" "$tmp/dom" || { echo "FAIL: $page: the page does not show: $want"; fail=1; }
done < "$root/site/browser/$page.txt"
[ $fail = 0 ] && echo "ok: $page in headless Chrome ($url)"
exit $fail
