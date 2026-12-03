# X_eTaL-algorithms tasks. Recipes call scripts/*.sh, which hold the logic
# and work without just too. `just` alone lists the recipes.

set positional-arguments

# List the recipes
default:
    @just --list

# Get and build xetal at the known-good commit (XETAL_COMMIT): work/xetal, bin/xetal
xetal:
    scripts/xetal.sh

# Get X_eTaL-libraries at the known-good commit (LIBRARIES_COMMIT): work/libraries
libraries:
    scripts/libraries.sh

# Get X_eTaL-data-structures at the known-good commit (DATA_STRUCTURES_COMMIT): work/data-structures
data-structures:
    scripts/data-structures.sh

# The known-good X_eTaL, X_eTaL-libraries and X_eTaL-data-structures: the pins and the binary's version
versions: xetal
    @echo "X_eTaL                 $(cat XETAL_COMMIT)"
    @echo "X_eTaL-libraries       $(cat LIBRARIES_COMMIT)"
    @echo "X_eTaL-data-structures $(cat DATA_STRUCTURES_COMMIT)"
    @bin/xetal --version | head -1

# Evaluate an expression with the known-good xetal, every library on XETAL_PATH: just eval "'+ r_/ 1 2 3"
eval expr:
    @scripts/xt eval --ascii -e "$1"

# Start a library from templates/Library: just new-lib Sorting so: "sorting algorithms"
new-lib name alias summary:
    scripts/new-lib.sh "$1" "$2" "$3"

# Run a library's test programs (or one): just run Sorting basics
run name prog="":
    @scripts/run-lib.sh "$1" ${2:+"$2"}

# Run a library's demos (or one): just demo Sorting bubble
demo name prog="":
    @scripts/run-lib.sh --demos "$1" ${2:+"$2"}

# The exported names and their types: just types Sorting
types name:
    @scripts/xt type "libs/$1/src/$1.xtl"

# Test every library with reg-rs: pinned types, test programs, demos
test:
    scripts/test-libs.sh

# Test one library: just test-lib Sorting
test-lib name:
    scripts/test-libs.sh "$1"

# Create missing baselines and accept new output for one library (review the diff!)
bless name:
    XETAL_BLESS=1 scripts/test-libs.sh "$1"

# The capability audit's probes (audit/, docs/audit.md), pinned by reg-rs
test-audit:
    scripts/test-audit.sh

# Reproduce the audit's timings: a_mend writes against a plain loop, recursion depth limits (minutes; not in the gate)
audit-timing *sizes:
    scripts/audit-timing.sh "$@"

# Build the live site into pages/ (not tracked): the catalog and each library's page (Yew on WebAssembly, the pinned X_eTaL)
pages:
    scripts/build-pages.sh

# The site's model tests, natively (the page's program run by the pinned xetal-play)
test-site:
    cd site && cargo test -q

# Serve a page's app locally, rebuilt on change: http://127.0.0.1:8492/ (8492 is this repo's port)
serve port="8492":
    cd site && trunk serve --release --port {{port}} --address 127.0.0.1

# Load a built page (default processes) in headless Chrome and check it shows X_eTaL's results
browser-check page="processes":
    scripts/browser-check.sh "$1"

# Publish the site: build pages/ from this commit and make it the gh-pages branch's only commit (needs a clean work tree)
publish:
    scripts/publish-pages.sh

# Check the published site in headless Chrome: every page runs X_eTaL (after just publish)
check-live *pages:
    scripts/check-live.sh "$@"

# American spellings only: every tracked file we own, British forms flagged
spelling:
    @scripts/check-spelling.py

# The full pre-commit gate
gate:
    scripts/gate.sh

# Show the agentrail saga state and the current step
status:
    agentrail status

# Open the saga plan
plan:
    @cat docs/plan.md

# The never-deferred checks: no build warning and clippy -D warnings, every Cargo workspace or those under the directories named (docs/toolchain.md)
warnings *dirs:
    scripts/check-warnings.sh {{dirs}}

# After rustup update: move rust-toolchain.toml to the new stable (or VERSION) and run the warning check
toolchain-bump *version:
    scripts/toolchain-bump.sh {{version}}
