# Asks for X_eTaL

Features X_eTaL-algorithms needs that X_eTaL (or X_eTaL-libraries)
does not have yet, and bugs found while building on them. This
repository does not change X_eTaL: each ask is filed here (and taken
to `../X_eTaL`), the library uses the workaround noted below or waits,
and the workaround is removed when the ask lands in the known-good
commit (`XETAL_COMMIT`, now bee71d5; X_eTaL-libraries at
`LIBRARIES_COMMIT`, now c7e812e).

Each entry: status (open, filed, landed, dropped), kind (feature, bug
or speed), which library needs it, why, a minimal repro or example,
and the workaround in use, in a table with the columns #, Status, Kind,
Ask, Libraries and Workaround.

| # | Status | Kind | Ask | Libraries | Workaround |
| - | ------ | ---- | --- | --------- | ---------- |
| X1 | open | speed | An in-place `a_mend` when the array has one owner: today every `v a_mend (i, x)` copies the whole array, also when it rebinds a `!` variable (`w! := w! a_mend (i, x)`), so n writes into an n-item array cost O(n^2) (128,000 writes take 128 s against 0.32 s for the same loop without them; docs/audit.md A3). A textbook sort, partition or heap does one write per step and becomes O(n) slower than the algorithm it teaches. Reusing the storage when nothing else holds the array (reference count of one, as copy-on-write array languages do) would keep the value semantics and make the write O(1) | Sorting, Windows, Prefix (textbook forms; planned); repro `audit/a3-amend.xtl`, timings `scripts/audit-timing.sh` | the libraries report counts (the textbook complexity) and say on each page that a write copies; timing comparisons say the textbook form pays it |
| X2 | open | feature | Self-calls in tail position in constant stack: a loop is guarded recursion (there is no while), and a tail-position loop overflows at two million calls (`error[stack-overflow]`), about where a non-tail recursion does (docs/audit.md A1, A2). With constant-stack tail calls an iterative process (SICP 1.2) would be iterative in space as well as state, and a loop over a large input would not need a depth limit | Processes (the iterative process's space), every textbook loop (planned); repro `audit/a2-tail-overflow.xtl` | `p_ower` for counted loops; inputs kept within a million steps; the Processes page states the stack growth |

Found by the capability audit (`docs/audit.md`), which also lists
what works and needs no ask.
