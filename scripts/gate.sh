#!/usr/bin/env bash
# The pre-commit gate: the known-good X_eTaL, X_eTaL-libraries and
# X_eTaL-data-structures,
# every library's tests (scripts/test-libs.sh, reg-rs), the audit's
# probes (scripts/test-audit.sh), the site (its model's tests, the pages
# built, each page checked in headless Chrome), every macro
# library type-checked, American spellings, then ASCII-only markdown
# for the docs we own.
#   scripts/gate.sh
set -euo pipefail
# A failing command is named, never a silent exit (set -e alone says nothing).
trap 'echo "gate: FAIL: line $LINENO: $BASH_COMMAND (exit $?)" >&2' ERR
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
"$root/scripts/xetal.sh" >/dev/null 2>&1 || { "$root/scripts/xetal.sh"; exit 1; }
"$root/scripts/libraries.sh" >/dev/null
"$root/scripts/data-structures.sh" >/dev/null
echo "ok: xetal $(cut -c1-7 XETAL_COMMIT), libraries $(cut -c1-7 LIBRARIES_COMMIT), data-structures $(cut -c1-7 DATA_STRUCTURES_COMMIT)"
"$root/scripts/test-libs.sh"
"$root/scripts/test-audit.sh"
for m in libs/*/src/*.xtlm; do
  [ -e "$m" ] || continue
  "$root/scripts/xt" type "$m" >/dev/null || { "$root/scripts/xt" type "$m"; echo "FAIL: $m"; exit 1; }
done
echo "ok: macro libraries"
for l in libs/*/src/*.xtl; do
  [ -e "$l" ] || continue
  out="$("$root/scripts/xt" lint "$l" 2>&1)" || true
  [ -z "$out" ] || { echo "$out"; echo "FAIL: lint $l"; exit 1; }
done
echo "ok: lint"
(cd site && cargo test -q >/dev/null 2>&1) || { (cd site && cargo test -q); echo "FAIL: site tests"; exit 1; }
echo "ok: site tests"
"$root/scripts/build-pages.sh" >/dev/null
for page in site/browser/*.txt; do "$root/scripts/browser-check.sh" "$(basename "$page" .txt)"; done
"$root/scripts/check-spelling.py" --self-test
"$root/scripts/check-spelling.py"
md=(README.md CHANGES.md)
for f in docs/*.md libs/*/README.md libs/*/docs/*.md; do [ -e "$f" ] && md+=("$f"); done
for f in "${md[@]}"; do sw-markdown-checker -f "$f" >/dev/null || { sw-markdown-checker -f "$f"; exit 1; }; done
echo "ok: markdown (${#md[@]} files)"
echo "gate: ok"
