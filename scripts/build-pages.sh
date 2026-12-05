#!/usr/bin/env bash
# Build the live site into pages/ (not tracked; just publish makes it
# the gh-pages branch): the catalog (site/catalog/index.html, its footer
# filled with the build's host, short sha, timestamp and the pins) and
# each library's page (site/, a Yew app on WebAssembly running the
# pinned X_eTaL), built by trunk with the GitHub Pages base path.
#   scripts/build-pages.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
scripts/xetal.sh >/dev/null 2>&1 || { scripts/xetal.sh; exit 1; }
scripts/libraries.sh >/dev/null
scripts/data-structures.sh >/dev/null
command -v trunk >/dev/null || { echo "build-pages: trunk not found (cargo install trunk)" >&2; exit 127; }
rm -rf pages; mkdir -p pages
(cd site && trunk build --release --public-url /X_eTaL-algorithms/processes/ --dist ../pages/processes >/dev/null)
# One app serves every library's page (it reads which from the URL):
# each page's directory is a copy, loading the app from processes/.
for page in prefix bisect fixed-point sorting windows; do cp -R pages/processes "pages/$page"; done
cp images/modern-xetal-logo.jpg images/favicon.ico site/style.css pages/
sed -e "s|@XETAL@|$(cut -c1-7 XETAL_COMMIT)|" -e "s|@LIBRARIES@|$(cut -c1-7 LIBRARIES_COMMIT)|" \
    -e "s|@DATA_STRUCTURES@|$(cut -c1-7 DATA_STRUCTURES_COMMIT)|" \
    -e "s|@HOST@|$(hostname -s)|" -e "s|@SHA@|$(git rev-parse --short HEAD)|" \
    -e "s|@TIMESTAMP@|$(date -u +%Y%m%dT%H%M%S)|" site/catalog/index.html > pages/index.html
touch pages/.nojekyll
echo "pages: built (catalog, processes, prefix, bisect, fixed-point, sorting, windows)"
