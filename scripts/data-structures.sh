#!/usr/bin/env bash
# Get X_eTaL-data-structures at the known-good commit in DATA_STRUCTURES_COMMIT: a
# clone in work/data-structures (gitignored), never a tracked copy, as
# scripts/libraries.sh gets X_eTaL-libraries (contract C5 in
# docs/xetal-data-structures-asks.md). Its libs/*/src go on XETAL_PATH after
# this repository's own, before X_eTaL-libraries' (scripts/xt, C6). Safe to run again. Progress goes
# to stderr; the last line (stdout) is the checked-out commit.
#   scripts/data-structures.sh
#   DATA_STRUCTURES_SOURCE=../X_eTaL-data-structures scripts/data-structures.sh   # from a local checkout
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
commit="$(tr -d '[:space:]' < "$root/DATA_STRUCTURES_COMMIT")"
source="${DATA_STRUCTURES_SOURCE:-https://github.com/softwarewrighter/X_eTaL-data-structures.git}"
clone="$root/work/data-structures"

if [ ! -d "$clone/.git" ]; then
    mkdir -p "$root/work"
    git clone --quiet "$source" "$clone" >&2
fi
if ! git -C "$clone" cat-file -e "$commit^{commit}" 2>/dev/null; then
    git -C "$clone" fetch --quiet origin >&2
fi
git -C "$clone" checkout --quiet --detach "$commit"
git -C "$clone" rev-parse --short HEAD
