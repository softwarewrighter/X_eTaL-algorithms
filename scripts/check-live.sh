#!/usr/bin/env bash
# Check the published site in headless Chrome: each page runs X_eTaL
# (scripts/browser-check.sh against https://softwarewrighter.github.io/X_eTaL-algorithms).
#   scripts/check-live.sh [page...]
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
pages=("$@"); [ ${#pages[@]} -gt 0 ] || for f in "$root"/site/browser/*.txt; do pages+=("$(basename "$f" .txt)"); done
code="$(curl -s -o /dev/null -w '%{http_code}' https://softwarewrighter.github.io/X_eTaL-algorithms/)"
[ "$code" = 200 ] || { echo "check-live: the catalog answers $code"; exit 1; }
echo "ok: catalog (200)"
for p in "${pages[@]}"; do XETAL_PAGES_URL=https://softwarewrighter.github.io/X_eTaL-algorithms "$root/scripts/browser-check.sh" "$p"; done
