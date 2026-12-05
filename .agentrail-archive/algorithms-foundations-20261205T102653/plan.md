# algorithms-foundations

Saga 1 of X_eTaL-algorithms; the full plan, decisions A1-A12 and later sagas are in docs/plan.md.


The research's initial vertical slices (addendum section 15:
factorial, Fibonacci, prefix sums, binary search, fixed points) plus
its v0.1 targets (linear and binary search, bubble, selection and
insertion sort, prefix sum, sliding window), as libraries with laws,
traces and comparisons.

1. **setup.** This scaffold: CLAUDE.md (agentrail briefing plus this
   repository's policy), README with copyright and license, CHANGES.md,
   justfile and scripts after X_eTaL-FBP (pins, `scripts/xt`, reg-rs
   library tests, `new-lib`, the gate, the spelling check), this plan,
   the asks files, the saga.
2. **capability-audit.** `docs/audit.md`: what the pinned X_eTaL and
   X_eTaL-libraries can do for algorithms, each finding a probe in
   `audit/` pinned by reg-rs (`scripts/test-audit.sh`, in the gate):
   recursion depth and whether a self-call in tail position runs in
   constant stack (A7), `p_ower` over tuple state as the loop, `a_mend`
   in a loop (the in-place write, and its cost per step), boxes of
   functions and quoted functions passed to a library function (for
   FixedPoint and the skeletons), collecting a trace as rows, `r_oll!`
   under `--seed`, timing with `[]TS`, Check, Numbers, Search, Lists,
   and a `.xtlm` macro. New asks as found.
3. **processes.** Library `Processes`: factorial and Fibonacci as
   computational processes (SICP 1.2): linear recursive, iterative
   (accumulator recursion), `p_ower` over state, array reduction and
   scan, tree recursion with its call count, fast doubling; each
   process also returned as data (the deferred operations of the
   recursive process, the state table of the iterative one, the call
   tree's counts); laws (all agree; agree with Numbers' `f_ib` and
   Combinatorics' `f_actorial`); demo: the processes side by side.
4. **prefix.** Library `Prefix`: inclusive and exclusive scans,
   suffix scans, prefix products, running extrema, the textbook
   accumulator loop beside `s_\`; differences as the inverse (a law);
   difference arrays for range updates; range sums from a prefix
   table; Hillis-Steele and Blelloch scans as level-by-level states
   with their work and depth counts (the bridge to X_eTaL-gpu); demo.
5. **bisect.** Library `Bisect`: linear search (textbook recursion,
   `i_ndexOf`, a mask), binary search iterative and recursive with its
   probe trace, lower and upper bounds, the whole-array bound (`'+ r_/
   v < x`, the count of smaller items, a law), every query at once,
   exponential and interpolation search with probe counts; agreement
   with Lists' `b_search` and Search's `p_osition`; demo.
6. **fixed-points.** Library `FixedPoint` (SICP 1.3): fixed-point
   iteration to a tolerance with its trace, average damping, the
   half-interval method, Newton's method from a numerical derivative,
   square and cube roots and the golden ratio as applications; laws
   (the result is a fixed point within tolerance); demo.
7. **elementary-sorts.** Library `Sorting`: bubble (with early exit),
   selection, insertion and Shell sort written out, each with a traced
   variant (frames and comparison and swap counts); properties
   (`so:s_orted?`, `so:p_ermutation?`, stability on keyed records);
   counts checked against their formulas on reversed and sorted inputs;
   agreement with `s_ort`; demo with bar frames.
8. **advanced-sorts.** `Sorting` continued: merge sort (top-down
   recursive and bottom-up by widths), quicksort (functional partition
   by masks, and Lomuto partitioning by `a_mend`), heapsort on an
   indexed heap vector, counting, radix and bucket sort, quickselect
   and top-k; traces and counts; the comparison table against `s_ort`
   and `g_rade`.
9. **windows.** Library `Windows`: fixed windows by `n_wise`, moving
   aggregates, maximum subarray (Kadane, and its scan form), two
   pointers (pair sum on sorted input, palindromes, partitioning),
   variable windows (the longest run under a bound), three-sum; each
   textbook form beside its array form; demo.
10. **release.** README catalog and status, plan review against what
    was learned, the Saga 2 steps written, the saga archived.

Every library step ends with the gate passing, its library page and
demo, CHANGES.md, this plan and the asks files updated, a commit and
a push.

