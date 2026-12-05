# X_eTaL-algorithms -- plan

Algorithms written in X_eTaL, the eXperimental Extensible Typed Array
Language: the classic computer-science algorithms (searching,
sorting, prefix operations, windows, dynamic programming, graphs,
strings, number theory, geometry ...) taught three ways side by side,
the textbook way, the functional way and the array way, each as an
X_eTaL library other repositories can import, its behavior pinned by
tests and its execution recorded as plain values a page can later
replay.

This document holds the architecture decisions, the roadmap (sagas and
steps) and the open questions. User-facing docs (README, library
pages) say what and how; saga and step talk lives only here.

Sources: `docs/research2.pdf` ("Keeping X_eTaL Simple", archival:
the review behind decision A13), `docs/research.pdf` (archival, NOT normative: the design
conversation that proposed X_eTaL-data-structures and this repository,
text and diagrams; the same file as
`../X_eTaL-data-structures/docs/research.pdf`), *Structure and
Interpretation of Computer Programs* (Abelson and Sussman; SICP) for
computational processes and abstraction, and the APL tradition for
whole-array formulations. DSA Studio (AGPL-3.0), which prompted the
research, is a reference for topic breadth only: nothing is copied
from it, problem texts and solutions here are original, and this
repository stays MIT.

## Where this repository sits

From the research's architecture diagram (p. 4) and integration
diagram (p. 36): dependencies point down only.

```
X_eTaL-algorithms        algorithms, processes, traces, comparisons
        |  (may depend on X_eTaL-data-structures; never the other way)
X_eTaL-data-structures   reusable representations: queues, heaps, graphs ...
        |
X_eTaL-libraries         reusable general X_eTaL (Check, Numbers, Search, Graphs ...)
        |
X_eTaL                   the language: core, macros, types, runtime, WASM
```

X_eTaL-data-structures is empty today (its first commit only). Until
it publishes libraries, this repository uses X_eTaL and
X_eTaL-libraries alone, and what it will need from
X_eTaL-data-structures is written down in
`docs/xetal-data-structures-asks.md`. That file is also the formal
contract for the dependency (C1-C10: direction, interfaces only,
concrete types, layout, the pin in `DATA_STRUCTURES_COMMIT` with a
clone in `work/`, its `libs/*/src` on `XETAL_PATH` after this
repository's own and before X_eTaL-libraries', X_eTaL compatibility,
local stand-ins, breaking changes) and lists each ask (DS0-DS5) with
its operations, laws, acceptance test and the step that needs it.

## What X_eTaL-libraries already has

Not to be duplicated here (the research's "reuse rather than
reinvent"); used through the pin, often as the independent oracle a
test compares against:

| Library | Relevant exports |
| ------- | ---------------- |
| Numbers | `g_cd l_cm i_sqrt p_rimes p_rime? f_actors d_ivisors b_ase d_igits f_ib` |
| Search | `p_osition m_erge t_opAt t_op k_th r_ank d_enseRank n_earest b_etween` |
| Lists | `d_eltas w_indows m_ovingMean r_unValues r_unLengths c_hunks b_search ...` |
| Sets, Grouping | set algebra, counts, mode; group-by and per-group aggregates |
| Graphs | `a_djacency w_eighted u_ndirected r_each s_hortest l_evels c_omponents ...` |
| Combinatorics | `f_actorial c_hoose c_ombinations p_ermutations s_ubsets p_owerset p_roduct` |
| Bits, Strings, Matrix | popcount, Gray code; find, split, occurrences; matrix algebra |
| Check | `i_s n_ear t_rue t_est a_nd r_eport ...`: the assertions every test here uses |

What this repository adds is what those do not do: several
implementations of one algorithm compared on the same inputs, the
process each generates (its steps, its state, its counts), the laws
the results obey, and the algorithms none of them has (sorts written
out, scans written out, bisection with its probes, fixed points,
windows, dynamic programming ...).

## Decisions

Numbered A1-A12 so commits and asks can cite them.

- **A1. X_eTaL implements; everything else serves.** Every algorithm
  is X_eTaL source. Rust, Yew and WASM (from Saga 1 step 4, A12) run, test,
  instrument and draw it; a page never re-implements an algorithm,
  it replays values X_eTaL computed (research section 16, "the UI
  must visualize state produced by X_eTaL execution").
- **A2. Libraries, laid out as in X_eTaL-libraries and X_eTaL-FBP.**
  `libs/<Name>/` with `src/`, `tests/` (reg-rs), `docs/README.md`,
  `demos/`, a short `README.md`. One library per algorithm family
  (Sorting, not BubbleSort). Names never repeat a standard library's
  or one of X_eTaL-libraries' (so no `Search`; bisection is
  `Bisect`).
- **A3. Several implementations per algorithm, where it teaches
  something** (research 4.2 and the SICP addendum): the *textbook*
  form (explicit state, guarded recursion standing in for the loop,
  `a_mend` for the in-place write), the *functional* form (recursion
  and immutable values, SICP style), the *array* form (whole-array
  primitives: masks, scans, grades, tables), and the built-in it
  should agree with (`s_ort`, `'+ s_\`, `i_ndexOf` ...). Not every
  algorithm needs every form; a form that adds nothing is left out.
  Sorting is never "call `s_ort`": the sorts are written out and
  compared with it.
- **A4. Execution is recorded as values.** A traced variant returns
  its result together with its trace: the successive states (one row
  per step, a matrix a bar chart or array view can replay) and its
  counters (comparisons, swaps, probes, calls, steps), as a tuple. No
  global mutation, no printing inside an algorithm. The trace protocol
  of the research (8.2) is designed later from these values, not
  before them, and shared with X_eTaL-data-structures (ask DS5).
  Uninstrumented variants stay uninstrumented, so timing compares
  like with like (research 7.3).
- **A5. Processes, not only results** (SICP 1.2). Where the shape of
  the computation is the lesson (recursive versus iterative versus
  array reduction; tree recursion; Hillis-Steele versus Blelloch scan),
  the library returns the process itself as data (the deferred
  operations, the state table, the levels) so a test pins it and a
  page can draw it.
- **A6. Laws and properties are tests.** Each library's tests check
  algebraic laws and properties, not just examples (research 10.2 and
  13): a sort's output is ordered and a permutation of its input,
  differences undo a prefix sum, a lower bound is the count of smaller
  items, every implementation agrees with every other. Inputs for
  property tests come from `r_oll!` under `--seed 1` (the tests run
  seeded), so they are random and repeatable. Results are compared
  with an independent oracle wherever one exists (a built-in or an
  X_eTaL-libraries function): differential testing inside X_eTaL,
  until Saga 5 adds Rust references and generated inputs.
- **A7. No unverified claims.** No claim of tail-call optimization,
  laziness, sharing, constant-time update or measured speed without a
  probe that shows it (research 15, "Do not claim ..."). Complexity is
  stated per implementation and checked by counts where it can be
  (comparisons of bubble sort on a reversed input are n(n-1)/2).
- **A8. Functions first, macros where they earn it.** Algorithm
  skeletons (divide and conquer, fixed point, frontier, backtracking,
  dynamic program, state machine) are tried as plain higher-order
  functions first; a `.xtlm` macro only where a function cannot do it
  (X_eTaL-libraries' rule: reading an argument's source, checking an
  embedded notation at compile time, creating named definitions).
  Saga 4 is where this is decided, with the research's macro families
  as candidates, not commitments.
- **A9. No dispatch, no dynamic types.** Representation choice is
  explicit (a different function or library), never generic dispatch,
  inheritance or type inspection (research 3.4 and the addendum).
- **A10. Pins.** X_eTaL and X_eTaL-libraries only at the commits in
  `XETAL_COMMIT` and `LIBRARIES_COMMIT`, cloned into `work/`, never
  tracked, never edited; a pin moves at a saga start or when an ask
  lands, in its own commit with every baseline re-run.
- **A11. Asks, not fixes.** A missing X_eTaL feature or bug goes in
  `docs/xetal-asks.md`; something needed from X_eTaL-data-structures
  in `docs/xetal-data-structures-asks.md`. Workarounds are named in
  the ask and on the library's page, never hidden.
- **A12. A live page early, then one per library.** The research's
  M0 starts with a Yew shell; first plan here put pages last (Saga 5),
  libraries first, as X_eTaL-FBP does. Changed with the user
  2026-11-28: the first live page comes right after the first library
  (Saga 1 step 4, `pages-shell`), so the trace shape (A4) is tried
  against a real page early. Rust and Yew on WASM run the pinned
  X_eTaL in the browser (after X_eTaL-demos' `shared/microscope`),
  published as the `gh-pages` branch, served locally on this
  repository's port 8492; each later library adds its page. Saga 5
  grows this shell into the full explorer.

- **A13. X_eTaL stays scalars, arrays and tuples.** Decided with the
  user 2026-11-28 (`docs/research2.pdf`): no recursive types, records,
  structs, sum types or nominal tags are asked of X_eTaL; linked
  structures are index-based (parallel arrays in a tuple, 0 for none),
  keyed items are a tuple of key and item vectors, choices are Int
  codes, and invariants are `v_alid?` functions and property tests.
  Recursive algorithms take arrays and node indices; they do not need
  recursive types. Asks to X_eTaL are for runtime improvements and
  bugs only (`docs/xetal-asks.md`: X1, in-place update of unshared
  arrays, consolidated with X_eTaL-data-structures' DS3; X2,
  constant-stack tail calls). Pages state an algorithm's operation
  counts (its complexity) apart from its measured cost under array
  copying, so the gain shows when X1 lands without the algorithm
  changing.

## The research's catalog, mapped to sagas

The research lists 30 modules (section 4.1) and the SICP additions
(addendum 4.2). They map onto sagas as follows; a module already
covered by X_eTaL-libraries is used, not rewritten.

| Research module | Where |
| --------------- | ----- |
| 01 Mathematics (factorial, Fibonacci, GCD, modular power) | Saga 1, Processes (the processes); GCD and Fibonacci values from Numbers |
| 02 Number theory | Saga 6 (Numbers covers sieve, primality, factors) |
| 03 Array operations; 05 Two pointers; 06 Sliding windows | Saga 1, Windows |
| 04 Searching | Saga 1, Bisect |
| 07 Prefix operations; 29 Parallel scan | Saga 1, Prefix |
| 08 Elementary sorting; 09 Advanced; 10 Non-comparison; 11 Selection | Saga 1, Sorting |
| 12 Divide and conquer; 13 Recursion; 14 Backtracking | Saga 4 |
| 15 Greedy | Saga 3 (with priority queues from X_eTaL-data-structures) |
| 16 Dynamic programming; 21 String algorithms | Saga 2 |
| 17 Trees; 18-20 Graphs | Saga 3 |
| 22 Bit manipulation; 23 Matrix; 24 Geometry; 25 Numerical; 26-28 | Saga 6 |
| 30 Functional algorithms; SICP processes, higher-order, fixed points | Saga 1 (Processes, FixedPoint), Saga 4 (skeletons) |

## Roadmap

### Saga 1: foundations (`algorithms-foundations`)

The research's initial vertical slices (addendum section 15:
factorial, Fibonacci, prefix sums, binary search, fixed points) plus
its v0.1 targets (linear and binary search, bubble, selection and
insertion sort, prefix sum, sliding window), as libraries with laws,
traces and comparisons.

1. **setup.** (Done.) This scaffold: CLAUDE.md (agentrail briefing plus this
   repository's policy), README with copyright and license, CHANGES.md,
   justfile and scripts after X_eTaL-FBP (pins, `scripts/xt`, reg-rs
   library tests, `new-lib`, the gate, the spelling check), this plan,
   the asks files, the saga.
2. **capability-audit.** (Done: asks X1, X2.) `docs/audit.md`: what the pinned X_eTaL and
   X_eTaL-libraries can do for algorithms, each finding a probe in
   `audit/` pinned by reg-rs (`scripts/test-audit.sh`, in the gate):
   recursion depth and whether a self-call in tail position runs in
   constant stack (A7), `p_ower` over tuple state as the loop, `a_mend`
   in a loop (the in-place write, and its cost per step), boxes of
   functions and quoted functions passed to a library function (for
   FixedPoint and the skeletons), collecting a trace as rows, `r_oll!`
   under `--seed`, timing with `[]TS`, Check, Numbers, Search, Lists,
   and a `.xtlm` macro. New asks as found.
3. **processes.** (Done.) Library `Processes`: factorial and Fibonacci as
   computational processes (SICP 1.2): linear recursive, iterative
   (accumulator recursion), `p_ower` over state, array reduction and
   scan, tree recursion with its call count, fast doubling; each
   process also returned as data (the deferred operations of the
   recursive process, the state table of the iterative one, the call
   tree's counts); laws (all agree; agree with Numbers' `f_ib` and
   Combinatorics' `f_actorial`); demo: the processes side by side.
4. **pages-shell.** (Done.) The first live page: a Rust/Yew/WASM app
   (after X_eTaL-demos' `shared/microscope` and its pages scripts)
   running the pinned X_eTaL and the Processes library in the
   browser, no server: choose n, see each process's result and its
   recorded process (deferred operations, state table) drawn from the
   values X_eTaL computed, beside the X_eTaL source; a catalog index;
   `just pages`, `just serve` (8492), `just publish` (the `gh-pages`
   branch), a headless-Chrome browser check in the gate and against
   the live site. Live at
   https://softwarewrighter.github.io/X_eTaL-algorithms/.
5. **prefix.** (Done; live.) Library `Prefix`: inclusive and exclusive scans,
   suffix scans, prefix products, running extrema, the textbook
   accumulator loop beside `s_\`; differences as the inverse (a law);
   difference arrays for range updates; range sums from a prefix
   table; Hillis-Steele and Blelloch scans as level-by-level states
   with their work and depth counts (the bridge to X_eTaL-gpu); demo.
6. **bisect.** (Done; live.) Library `Bisect`: linear search (textbook recursion,
   `i_ndexOf`, a mask), binary search iterative and recursive with its
   probe trace, lower and upper bounds, the whole-array bound (`'+ r_/
   v < x`, the count of smaller items, a law), every query at once,
   exponential and interpolation search with probe counts; agreement
   with Lists' `b_search` and Search's `p_osition`; demo.
7. **fixed-points.** (Done; live.) Library `FixedPoint` (SICP 1.3): fixed-point
   iteration to a tolerance with its trace, average damping, the
   half-interval method, Newton's method from a numerical derivative,
   square and cube roots and the golden ratio as applications; laws
   (the result is a fixed point within tolerance); demo.
8. **elementary-sorts.** (Done; live.) Library `Sorting`: bubble (with early exit),
   selection, insertion and Shell sort written out, each with a traced
   variant (frames and comparison and swap counts); properties
   (`so:s_orted?`, `so:p_ermutation?`, stability on keyed items (a tuple of key and item vectors, A13));
   counts checked against their formulas on reversed and sorted inputs;
   agreement with `s_ort`; demo with bar frames. As built: one loop per
   sort carries (keys, positions, states, comparisons, swaps, tracing),
   so the plain, traced and keyed forms share it; a state is recorded
   per outer step (pass, placement, insertion), not per comparison, so
   a trace is n rows; the rank sort (`g_rade g_rade v` as a table of
   comparisons) is the array form; `so:i_nversions` ties the swap
   counts of bubble and insertion sort together.
9. **advanced-sorts.** (Done; live.) `Sorting` continued: merge sort (top-down
   recursive and bottom-up by widths), quicksort (functional partition
   by masks, and Lomuto partitioning by `a_mend`), heapsort on an
   indexed heap vector, counting, radix and bucket sort, quickselect
   and top-k; traces and counts; the comparison table against `s_ort`
   and `g_rade`. As built: merge sort three ways (functional on
   positions, which gives the stable keyed form and `so:m_erge`;
   top-down on index ranges writing back by `a_mend`, a state per
   merge; bottom-up, a state per width), counts (comparisons, moves);
   the mask quicksort turned out stable (masks keep order); quickselect
   and top-k share Lomuto's partition and agree with X_eTaL-libraries'
   Search `k_th` and `t_op`; one stable counting order serves counting
   sort, radix sort (a state per digit) and bucket sort (distribute by
   counting order, then one insertion pass); `demos/compare.xtl` is the
   comparison table, copied into the library page. Heapsort's bound is
   stated as measured (within 2n floor(log2 n) on every input tested),
   not proved. The page shows eight sorts on one step slider (radix
   only for numbers of 0 or more).
10. **windows.** (Done; live; X_eTaL-data-structures pinned.) Library `Windows`: fixed windows by `n_wise`, moving
   aggregates, maximum subarray (Kadane, and its scan form), two
   pointers (pair sum on sorted input, palindromes, partitioning),
   variable windows (the longest run under a bound), three-sum; each
   textbook form beside its array form; demo. As built: the first
   import of X_eTaL-data-structures (DATA_STRUCTURES_COMMIT 9ebb068,
   pinned in its own commit; Deque used through its exports for the
   monotonic deque of the sliding maximum, traced with its pushes and
   pops); moving sums three ways (loop, prefix table, `n_wise`); each
   textbook loop paired with a table or scan form; Lists `w_indows`
   and `m_ovingMean` as oracles. The page footer names the
   data-structures pin.
11. **release.** (Done.) README catalog and status, plan review against what
    was learned, the Saga 2 steps written, the saga archived.

What Saga 1 taught (the review at its release):

- Every textbook loop paid a copy per write (A3, X1) and a stack frame
  per step (A2, X2); counts carried the textbook complexity and the
  pages said so. X1 has landed in X_eTaL (not yet pinned): Saga 2
  starts by moving the pins and taking that workaround out.
- The pair "textbook loop beside array form" held up in every
  library; the array form is usually shorter, and its laws (agreement
  with the loop and an oracle) found every bug before a page did.
- A trace as `(result, states, counts)` with one row per step was
  enough for every page so far (A3, A4; DS5): a page reads the rows
  back from the printed output. Fixed-width rows (a deque padded with
  0) keep a trace an array.
- X_eTaL-data-structures through its exports (C2) worked at the first
  import (Windows' Deque); its conventions (item first, a sample for
  an empty one) are its own, as C2 allows.
- A comparison of neighbors is the drop-and-compare form, not
  `n_wise` (X4 dropped); sorted rows of a matrix stay open (Q6).

### Saga 2: dynamic programming and strings (`algorithms-dp-strings`)

The research's first-five list's edit distance and the classic tables:
each table a value (a matrix, one row per prefix), its traceback a
value, the page replaying the table filling in as a heat map grid.
Recursion with memo beside the bottom-up table beside the array form
(a row computed from the previous one by a scan), as Saga 1 paired
loops and arrays.

1. **pins.** Move X_eTaL (to the newest pushed commit, {xs} or later),
   X_eTaL-libraries ({ls} or later) and X_eTaL-data-structures ({ds} or
   later) in their own commits, working through X_eTaL's breaking
   changes since bcdd353 (its `docs/X_eTaL-algorithms-asks.md`: globals
   assigned in functions, M6, with `xetal lint --fix`); every baseline
   and page re-run. Then X1's workaround goes: the library pages' and
   audit A3's "a write copies" text rewritten from new timings
   (`scripts/audit-timing.sh`), the probes re-pinned.
2. **edit-distance.** Library `Alignment`: edit distance (Levenshtein)
   by plain recursion (its call count, why a table), memoized, the
   bottom-up table and row by row; the traceback as a list of
   operations; LCS by the same table shape with its traceback;
   weighted costs as a tuple. Page: two words, the table filling in,
   the path back.
3. **subsequences.** Library `Subsequence`: the longest increasing
   subsequence by the O(n^2) table and by patience piles with
   bisection (Bisect's `l_ower`, from Saga 1), the subsequence itself
   recovered; maximum-sum and counting variants. Page: the piles.
4. **knapsack.** Library `Knapsack`: 0/1 and unbounded knapsack, coin
   change (fewest coins and number of ways), subset sum; each by its
   table and by a row updated in place (now cheap, X1), the chosen
   items recovered. Page: the capacity table.
5. **string-search.** Library `TextSearch`: naive search, KMP (its
   failure function as a value), the Z function, Rabin-Karp (rolling
   hash, its false matches counted), Boyer-Moore-Horspool (the shift
   table); every match position checked against X_eTaL-libraries'
   Strings as the oracle. Page: a pattern sliding along a text with
   each algorithm's comparisons counted.
6. **release.** README, plan review, Saga 3's steps, archive.

Every library step ends with the gate passing, its library page and
demo, CHANGES.md, this plan and the asks files updated, a commit and
a push.

### Later sagas (outline; steps written when each starts)

- **Saga 3: trees, graphs and greedy.** Tree algorithms (traversals,
  height, diameter, LCA) on a binary tree in parallel arrays (A13), each
  four ways on one tree: recursive DFS by node index, iterative DFS
  with X_eTaL-data-structures' Stack, frontier BFS by array selection,
  matrix reachability (research2, section 10). BFS twice (queue versus the
  research's frontier vector `f' = (A . f) and not v`), DFS, components,
  cycles, topological order, Dijkstra, Bellman-Ford, Floyd-Warshall,
  A*, Prim and Kruskal, interval scheduling, Huffman. Uses
  X_eTaL-libraries' Graphs and X_eTaL-data-structures' queues, heaps,
  union-find and graph representations (asks DS1-DS4): blocked on
  those, or written with local stand-ins named as workarounds.
- **Saga 4: recursion, backtracking and skeletons.** Hanoi, N-queens,
  permutations, subsets, Sudoku, maze; divide and conquer as a skeleton;
  the research's skeleton families (A8) tried as functions, then as
  macros only where a function falls short.
- **Saga 5: the explorer site.** The Saga 1 page shell (A12) grown
  into the research's explorer: the catalog generated from the libraries, the recorded traces
  replayed (bar chart, array cells, grid, levels), source and decorated
  source shown, Rust reference implementations with property-based
  differential tests, GitHub Pages; port 8492. The trace shape agreed
  with X_eTaL-data-structures (ask DS5).
- **Saga 6: the rest of the catalog.** Number theory beyond Numbers,
  bit manipulation, matrix algorithms, geometry (convex hull,
  intersection, point in polygon), numerical methods, combinatorial,
  randomized, compression (run-length, Huffman, LZW, delta), parallel
  (sorting networks, parallel reduction).

## Open questions

- **Q1. How expensive is an `a_mend` loop?** Answered by the audit
  (A3): every write copies the array, so a textbook sort pays O(n) per
  write; the pages state it, the counts carry the textbook complexity,
  and ask X1 asks for an in-place update.
- **Q2. Can a library take a function argument cleanly?** Yes (audit
  A5): `{ f_ g -> ... }` with a quoted function from the caller, types
  inferred. FixedPoint and the skeletons are plain functions.
- **Q3. Tail calls.** Not constant stack (audit A2; ask X2): an
  iterative process is iterative in state, not space, and the
  Processes page says so; `p_ower` is the bounded-space counted loop.
- **Q4. Trace size.** A trace of every state of a 1000-item sort is a
  million numbers; traced variants are for teaching sizes, and the
  page (Saga 5) will need a bound. Decided when the explorer is built.
- **Q5. X_eTaL-data-structures' shape.** Answered: it publishes in
  the `libs/<Name>/src` layout at the same X_eTaL pin and accepts the
  contract (C1-C10), so the pin is the same mechanism; first pinned by
  Windows (Saga 1 step 10).
- **Q6. Sorted rows of a matrix.** `so:s_orted?` compares items, so it
  checks a vector. Checking that the rows of a matrix are in order
  (the order `s_ort` gives a matrix) needs a comparison of whole rows,
  item by item until they differ; `(-1 d_rop m) <= 1 d_rop m` compares
  item by item instead. Raised in review of ask X4 (dropped). Open:
  decided if a library here sorts rows (advanced sorts, step 9, or
  later), as a written-out lexicographic comparison first.
