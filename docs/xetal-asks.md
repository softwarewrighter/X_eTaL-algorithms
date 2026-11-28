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

## Policy: X_eTaL stays scalars, arrays and tuples

Decided with the user, 2026-11-28 (`docs/research2.pdf`, "Keeping
X_eTaL Simple", archival): X_eTaL's data is scalars, homogeneous
arrays and fixed-shape tuples, with functions and inferred static
types. This repository asks X_eTaL for **runtime and implementation
improvements and bug fixes only**, never for new kinds of data or
types. Every algorithm here is written with what the core has:

- Linked structures (lists, trees, graphs, tries) are index-based:
  parallel arrays of values and child or next indices, 0 for none, in
  a tuple (a tree is `(values, left, right)`); a recursive algorithm
  takes the arrays and a node index. Recursive algorithms do not need
  recursive types.
- Keyed items (a stable sort's test, a priority queue's entries) are a
  tuple of a key vector and an item vector, never a record.
- Choices (a node's color, an event's kind) are small Int codes.
- Structural invariants (indices in range, ordering, balance) are
  checked by `v_alid?` functions and property tests in the libraries,
  not by the type checker.
- Named access, where it helps reading, comes from libraries and
  macros (X_eTaL-libraries' Tags), which expand to ordinary tuples.

Not asked for, by this policy (with what is used instead):

| Not asked | Instead |
| --------- | ------- |
| Recursive types (a SICP cons list, a tree of nested nodes) | index arrays; a native vector for lists |
| Records, structs | tuples, with Tags where names help |
| Sum types, algebraic data types | Int codes, guarded by `v_alid?` |
| Nominal tag types | conventions and exported constructors (data-structures contract C2); to be weighed only if mixing structurally equal tuples causes real bugs |
| Native collection handles (Rust extensions) | X_eTaL arrays and tuples; not a prerequisite for anything here |
| Generic dispatch, inheritance, dynamic types | explicit functions per representation (plan A9) |

## The asks

| # | Status | Kind | Ask | Libraries | Workaround |
| - | ------ | ---- | --- | --------- | ---------- |
| X1 | open, consolidated with X_eTaL-data-structures' DS3 (one ask, one benchmark) | speed | An in-place update when the array has one owner, for `a_mend` and for appending by `c_at`: today every `v a_mend (i, x)` copies the whole array, also when it rebinds a `!` variable (`w! := w! a_mend (i, x)`), so n writes into an n-item array cost O(n^2) (128,000 writes take 128 s against 0.32 s for the same loop without them; docs/audit.md A3). A textbook sort, partition or heap does one write per step and becomes O(n) slower than the algorithm it teaches. Reusing the storage when nothing else holds the array (reference count of one, as copy-on-write array languages do) would keep the value semantics and make the write O(1). This is a runtime optimization, not a language change: values stay immutable, aliases and old versions unchanged; the reuse must respect views (`d_rop` gives one) and, for appends, needs spare capacity and geometric growth to be amortized O(1). X_eTaL-data-structures measured the same cost for `c_at` (32,000 pushes: 4.97 s against 0.09 s for the loop) and files it as its DS3; the two are taken to X_eTaL as one ask with both benchmarks as acceptance tests | Sorting, Windows, Prefix (textbook forms; planned); repro `audit/a3-amend.xtl`, timings `scripts/audit-timing.sh` | the libraries report counts (the textbook complexity) and say on each page that a write copies; timing comparisons say the textbook form pays it |
| X2 | open, a priority | speed | Self-calls in tail position in constant stack (a runtime change to how calls execute, no new syntax or type): a loop is guarded recursion (there is no while), and a tail-position loop overflows at two million calls (`error[stack-overflow]`), about where a non-tail recursion does (docs/audit.md A1, A2). With constant-stack tail calls an iterative process (SICP 1.2) would be iterative in space as well as state, and a loop over a large input would not need a depth limit | Processes (the iterative process's space), every textbook loop (planned); repro `audit/a2-tail-overflow.xtl` | `p_ower` for counted loops; inputs kept within a million steps; the Processes page states the stack growth |

Found by the capability audit (`docs/audit.md`), which also lists
what works and needs no ask. Both are within the policy above: they
change how X_eTaL runs what it already has, not what it can express.
The research recommends them as the two priorities (research2,
sections 7 and 11).
