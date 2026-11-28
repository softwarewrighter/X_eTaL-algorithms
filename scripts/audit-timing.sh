#!/usr/bin/env bash
# The timings behind docs/audit.md A1-A3, reproduced (not in the gate:
# they take minutes and vary by machine): recursion depth limits, and
# n writes by a_mend against the same loop without them, for growing n.
#   scripts/audit-timing.sh            # n = 2000 8000 32000
#   scripts/audit-timing.sh 128000     # other sizes
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
xetal="$root/bin/xetal"
[ -x "$xetal" ] || "$root/scripts/xetal.sh" >&2
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
sizes=("$@"); [ ${#sizes[@]} -gt 0 ] || sizes=(2000 8000 32000)
secs() { local t0 t1; t0=$(date +%s.%N 2>/dev/null || date +%s); "$xetal" run "$1" >/dev/null 2>&1 || true; t1=$(date +%s.%N 2>/dev/null || date +%s); echo "$t1 - $t0" | bc; }
printf '%-8s %-12s %-12s\n' n "a_mend (s)" "plain (s)"
for n in "${sizes[@]}"; do
  printf 'u:w_r := { (v, i) -> i > t_ally v ? v; u:w_r (v a_mend (i, 7), i + 1) }\nt_ally u:w_r ((%s) r_eshape 0, 1)\n' "$n" > "$tmp/amend.xtl"
  printf 'u:w_r := { (v, i) -> i > %s ? v; u:w_r (v, i + 1) }\nt_ally u:w_r ((%s) r_eshape 0, 1)\n' "$n" "$n" > "$tmp/plain.xtl"
  printf '%-8s %-12s %-12s\n' "$n" "$(secs "$tmp/amend.xtl")" "$(secs "$tmp/plain.xtl")"
done
for kind in tail nontail; do
  for n in 500000 1000000 2000000; do
    if [ $kind = tail ]; then printf 'u:c_ount := { n acc -> n = 0 ? acc; (n - 1) u:c_ount acc + 1 }\n%s u:c_ount 0\n' "$n"
    else printf 'u:s_um := { n -> n = 0 ? 0; n + u:s_um n - 1 }\nu:s_um %s\n' "$n"; fi > "$tmp/deep.xtl"
    out="$("$xetal" run "$tmp/deep.xtl" 2>&1 | head -1 || true)"
    printf '%-8s depth %-8s %s\n' "$kind" "$n" "$out"
  done
done
