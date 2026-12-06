# Asks for X_eTaL

Features X_eTaL-algorithms needs that X_eTaL (or X_eTaL-libraries)
does not have yet, and bugs found while building on them. This
repository does not change X_eTaL: each ask is filed here (and taken
to `../X_eTaL`), the library uses the workaround noted below or waits,
and the workaround is removed when the ask lands in the known-good
commit (`XETAL_COMMIT`, now 7d726a4; X_eTaL-libraries at
`LIBRARIES_COMMIT`, now 98e174e).

X_eTaL answers this file in its `docs/X_eTaL-algorithms-asks.md`
(generated from its ledger, where these asks are AL1-AL3); re-checked
2026-12-05 at X_eTaL 0e0787a, which also lists the breaking changes
since this repository's pin that the next pin move must work through.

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
| X1 | landed upstream 2026-12-05 (X_eTaL b9b39ee8, its step 225, D236; its ledger's AL1), not yet pinned: the pin moves at Saga 2's start, when the workarounds go; one ask with X_eTaL-data-structures' DS3 (the same text in both files, under Details) | speed | An in-place update when the array has one owner, for `a_mend` and for appending by `c_at`: today every `v a_mend (i, x)` copies the whole array, also when it rebinds a `!` variable (`w! := w! a_mend (i, x)`), so n writes into an n-item array cost O(n^2) (128,000 writes take 128 s against 0.32 s for the same loop without them; docs/audit.md A3). A textbook sort, partition or heap does one write per step and becomes O(n) slower than the algorithm it teaches. Reusing the storage when nothing else holds the array (reference count of one, as copy-on-write array languages do) would keep the value semantics and make the write O(1). This is a runtime optimization, not a language change: values stay immutable, aliases and old versions unchanged; the reuse must respect views (`d_rop` gives one) and, for appends, needs spare capacity and geometric growth to be amortized O(1). X_eTaL-data-structures measured the same cost for `c_at` (32,000 pushes: 4.97 s against 0.09 s for the loop) and files it as its DS3; the two are taken to X_eTaL as one ask with both benchmarks as acceptance tests | Sorting, Windows, Prefix (textbook forms; planned); repro `audit/a3-amend.xtl`, timings `scripts/audit-timing.sh` | the libraries report counts (the textbook complexity) and say on each page that a write copies; timing comparisons say the textbook form pays it |
| X2 | filed, a priority; planned there as step 226 (tail-calls; its ledger's AL2) | speed | Self-calls in tail position in constant stack (a runtime change to how calls execute, no new syntax or type): a loop is guarded recursion (there is no while), and a tail-position loop overflows at two million calls (`error[stack-overflow]`), about where a non-tail recursion does (docs/audit.md A1, A2). With constant-stack tail calls an iterative process (SICP 1.2) would be iterative in space as well as state, and a loop over a large input would not need a depth limit | Processes (the iterative process's space), every textbook loop (planned); repro `audit/a2-tail-overflow.xtl` | `p_ower` for counted loops; inputs kept within a million steps; the Processes page states the stack growth |
| X3 | filed (its ledger's AL3; not yet planned there) | bug | A tuple pattern rebinds an immutable name: `x := 5` then `x := 6` is `error[rebind]`, but `a := 1` then `(a, c) := (3, 4)` binds a again without a word (a is 3), and so does a second pattern binding the same name. A program can silently lose a value it meant to keep (met in the Prefix demo, which bound `counts` twice). Expected: `error[rebind]` at the pattern, as for a plain binding | any program; repro `audit/a11-pattern-rebind.xtl` (pinned as it behaves now) | distinct names in every pattern (the Prefix demo was fixed so) |
| X4 | dropped, 2026-12-01: not a language change | feature | Asked: `n_wise` with a comparison over Floats or Chars (`2 '<= n_wise v`, is each neighbor pair in order?), refused at type check because `n_wise` is `(a -> a -> a) -> Int -> a -> a`. Dropped on review (the cross-repository agent's answer, accepted): `n_wise` folds f over each window (`3 'f n_wise` is `a f (b f c)` per window), so f's result goes back in as an argument and must be the items' type; the proposed `(a -> a -> b)` holds only for windows of 2. The order check is the drop-and-compare form, `(-1 d_rop v) <= 1 d_rop v`, which is what an array programmer writes anyway, not a workaround. If a name is wanted for it, it is an ask to X_eTaL-libraries (a pairwise function in Lists beside `d_eltas`), used through `LIBRARIES_COMMIT`; none is filed. Checking the rows of a matrix for order needs a comparison of whole rows, a separate question (plan Q6) | Sorting (`so:s_orted?`); probe `audit/a12-nwise-compare.xtl`, kept pinned: the refusal is the designed behavior | none needed: `so:s_orted?` compares two `d_rop`s |

Found by the capability audit (`docs/audit.md`), which also lists
what works and needs no ask. Both are within the policy above: they
change how X_eTaL runs what it already has, not what it can express.
The research recommends them as the two priorities (research2,
sections 7 and 11).

## Details

### DS3 / X1: reuse an array's storage when nothing else holds it (one ask, two repositories)

Filed in both X_eTaL-data-structures (`docs/xetal-asks.md`, DS3) and
X_eTaL-algorithms (`docs/xetal-asks.md`, X1), with the same text, as
one ask: the X_eTaL ledger can take it as a single row with both
numbers. Kind: speed (a runtime change; no syntax, type or semantic
change). Priority: the first of the two runtime asks research2
(section 11) names; X1's sibling X2 (constant-stack tail calls) is
separate.

**What is slow.** On the pinned bee71d5 every `v a_mend (i, x)` and
every `s c_at x` copies the whole array, also when nothing else can
see the old one and also when it rebinds a `!` variable
(`w! := w! a_mend (i, x)`). So one write or one push is O(n), and a
structure or algorithm built from n of them is O(n^2): every
array-backed push, heap sift, union-find link, Fenwick update and
textbook swap is O(n) slower than the operation it teaches. `d_rop`
is already a view (n pops of `-1 d_rop s` grow linearly).

**Benchmarks** (natively, `xetal run`, an Apple Silicon Mac):

Pushes by `c_at`, and the same loop writing by `a_mend` (from
X_eTaL-data-structures):

```
u:f_ill := { (s, k) -> k = 0 ? s; u:f_ill (s c_at k, k - 1) }
t_ally u:f_ill (0 t_ake 0, 32000)
```

| n | loop alone | `c_at` | `a_mend` (`s a_mend (k, k)` into a vector of n) |
| - | ---------- | ------ | ----------------------------------------------- |
| 8,000 | 0.02 s | 0.33 s | 0.41 s |
| 16,000 | 0.05 s | 1.29 s | 1.59 s |
| 32,000 | 0.09 s | 4.97 s | 6.10 s |

n writes by `a_mend` into an n-item array (from X_eTaL-algorithms,
`docs/audit.md` A3, repro `audit/a3-amend.xtl`; a `!` variable
measured the same, 5.9 s at 32,000):

| n | n writes by `a_mend` | the same loop, no writes |
| - | -------------------- | ------------------------ |
| 2,000 | 0.04 s | 0.01 s |
| 8,000 | 0.54 s | 0.02 s |
| 32,000 | 7.9 s | 0.08 s |
| 128,000 | 128 s | 0.32 s |

**What is asked.** Reuse the storage in place when no live reference
can observe the old value (a reference count of one, or a uniqueness
analysis: X_eTaL's choice), for `a_mend` and for extending by `c_at`.

**What must not change** (research2 section 7):

- Value semantics: after `v2 := v1 a_mend (2, 99)`, `v1` is unchanged
  whenever it is still reachable; aliases and old versions see
  nothing. Persistence is the point of both repositories' structures.
- Views hold their buffer: a `d_rop` view shares storage, so a unique
  view is not by itself safe to extend or amend in place (offsets and
  retained slices count).
- Reuse makes a write O(1); an append is amortized O(1) only with
  spare capacity and geometric growth as well.

**Accepted when:**

1. The tables above grow linearly in n: 32,000 pushes by `c_at`, and
   32,000 writes by `a_mend` (on a recursive parameter and on a `!`
   variable), each within a small factor of the loop alone.
2. Persistence still holds: a program that keeps an old version, then
   updates the new one, still sees the old one unchanged (both
   repositories' laws tests do this: Stack, Queue, Deque, Ring laws in
   X_eTaL-data-structures keep earlier versions and check them after
   later operations).
3. Every baseline of both repositories is unchanged at the new pin.

**Workaround until then:** batch where an algorithm allows
(`st:p_ushAll`: one copy for many items); libraries report operation
counts (the textbook complexity) and every page states the measured
cost on the pinned runtime.
