# Asks for X_eTaL-data-structures

What X_eTaL-algorithms needs from
[X_eTaL-data-structures](https://github.com/softwarewrighter/X_eTaL-data-structures),
the sibling repository of reusable data-structure libraries, and the
terms on which this repository depends on it. This file is the formal
record of that dependency: the contract (how the dependency works),
then each ask (what is needed, by when, how it is accepted).

This repository does not write X_eTaL-data-structures' libraries and
never edits that repository. Each need is filed here (and taken to
`../X_eTaL-data-structures`); until it lands, the algorithm that needs
it waits or uses a local stand-in, named as the workaround below and
on its library page.

## The contract

C1-C9 can be cited from commits, library pages and the plan.

- **C1. Direction.** X_eTaL-algorithms may depend on
  X_eTaL-data-structures. X_eTaL-data-structures never depends on
  X_eTaL-algorithms (no import, no pin, no reference in code), and
  there is no cycle through any other repository. Both depend on
  X_eTaL and may depend on X_eTaL-libraries.
- **C2. Interfaces, not representations.** This repository uses a
  data structure only through its library's exported (`l:`)
  functions. X_eTaL has no opaque types, so a structure's
  representation (a tuple of arrays, an index vector) is visible; this
  repository does not take it apart with a pattern, index into it or
  build one by hand (SICP's abstraction barrier, the research's
  section 2.2 of the addendum). A page may draw the representation
  (research 3.3, "memory layout") only through an exported accessor
  meant for that. So X_eTaL-data-structures is free to change a
  representation without breaking this repository, as long as the
  exported functions keep their types and laws.
- **C3. Concrete types, no dispatch.** Every ask is for concrete
  element types (Int items; Float priorities where named), not
  generics, dynamic types or dispatch (research 3.4; plan A9). Another
  element type is a separate ask.
- **C4. Layout.** X_eTaL-data-structures publishes each library the
  way X_eTaL-libraries does: `libs/<Name>/src/<Name>.xtl` (and a
  `.xtlm` if a macro earns its place), with reg-rs tests, a reference
  page listing every export with its type, and `##` doc comments. A
  library name must not repeat a standard library's, one of
  X_eTaL-libraries' or one of this repository's.
- **C5. The pin.** This repository uses X_eTaL-data-structures only at
  a known-good, committed and pushed commit, recorded in
  `DATA_STRUCTURES_COMMIT` and cloned into `work/data-structures`
  (gitignored, never tracked, never edited) by
  `scripts/data-structures.sh`, written after `scripts/libraries.sh`
  (with a `just data-structures` recipe and a line in the gate). The
  pin moves at a saga start or when an ask lands, never mid-step, in
  its own commit (category `vendor` in `CHANGES.md`) with every
  baseline re-run and this file's statuses updated.
- **C6. Search path.** `scripts/xt` puts this repository's
  `libs/*/src` first, then X_eTaL-data-structures' `libs/*/src`, then
  X_eTaL-libraries'. An importer chooses its own alias (`"q:" u_se<
  "Queue"`); the aliases below are recommendations.
- **C7. X_eTaL compatibility.** A pinned X_eTaL-data-structures commit
  must pass its own baselines at this repository's `XETAL_COMMIT` (the
  simplest way: both repositories pin the same X_eTaL commit; this
  repository pins `bee71d5` now). When they differ, this repository
  moves its X_eTaL pin first or waits; it does not run another
  repository's libraries on an X_eTaL they were not tested with.
- **C8. Stand-ins.** While an ask is open, a library here may carry
  the smallest local stand-in that serves it: private (`h:`) helpers
  inside the library that needs them, never exported, never a library
  of its own, named in the ask's Workaround column and on the
  library's page. When the ask lands in the pinned commit the stand-in
  is deleted in the same commit that switches to the import, and the
  tests must pass unchanged (the laws below are what both satisfy).
- **C9. Changes and breakage.** A change to an export's type or laws
  in X_eTaL-data-structures is a breaking change for this repository;
  it should be noted in that repository's `CHANGES.md`. This
  repository finds it when it moves the pin (C5), adapts in that same
  commit, and records it here.

## Status

At the time of writing (2026-11-28) X_eTaL-data-structures holds its
first commit and the research only (`docs/research.pdf`, the same
conversation this repository's plan comes from), so every ask is
open and nothing is pinned: `DATA_STRUCTURES_COMMIT` does not exist
yet.

| # | Status | Ask | Needed by | Workaround |
| - | ------ | --- | --------- | ---------- |
| DS0 | open | Published, pinnable libraries (C4), pushed | before any import; first needed by Saga 3 | none needed yet |
| DS1 | open | Queue, deque and stack of Ints | Windows (Saga 1 step 10, the monotonic deque of the sliding-window maximum); Saga 3 (queue BFS, iterative DFS); Saga 4 (backtracking) | step 10: an `h:` deque stand-in inside Windows (C8) |
| DS2 | open | Binary heap / priority queue of (Float priority, Int item) | Saga 3 (Dijkstra, Prim, A*, Huffman, interval scheduling); Sorting heapsort (Saga 1 step 9) is unaffected | heapsort keeps its own indexed heap vector: a sort that owns its heap is the textbook form, not a stand-in |
| DS3 | open | Union-find (disjoint sets) | Saga 3 (Kruskal, components by union) | Saga 3 waits or uses an `h:` stand-in (C8) |
| DS4 | open | Graph representations and conversions | Saga 3 (every graph algorithm) | X_eTaL-libraries' Graphs for the adjacency-matrix form; the rest waits |
| DS5 | open | The shared trace shape and visualizer components | Saga 5 (the explorer); the first page (Saga 1 step 4) | this repository's traces are plain tuples (plan A4) and step 4's page draws them with its own components, to be replaced when DS5 lands |

## The asks in detail

Signatures are written in X_eTaL's notation as this repository
expects to call them; names, aliases and exact argument order are
X_eTaL-data-structures' to decide, as long as each operation exists
with the stated meaning and laws. "Structure" below is whatever value
the library uses (C2). Each structure is a value: every operation
returns a new structure and leaves its argument unchanged.

### DS0. Published, pinnable libraries

- What: C4's layout, at least one library pushed to `main`, its
  baselines passing at a stated X_eTaL commit (C7).
- Accepted when: this repository can add `DATA_STRUCTURES_COMMIT`,
  clone it (C5), put its `libs/*/src` on the path (C6) and import a
  library in a test that passes.

### DS1. Queue, deque and stack of Ints (recommended alias `q:`, `dq:`, `st:`)

| Operation | Meaning |
| --------- | ------- |
| `e_mpty @` | the empty structure |
| `s q:p_ush x` | x added at the back (queue), front or back (deque: two operations), top (stack) |
| `q:p_op s` | `(s2, x)`: the item removed from the front (queue), front or back (deque), top (stack), and the rest |
| `q:p_eek s` | the item `p_op` would remove, without removing it |
| `q:s_ize s`, `q:e_mpty? s` | how many items; whether there are none |
| `q:i_tems s` | the items as an Int vector, front first (for tests and drawing) |
| `q:v_alid? s` | the structure's invariant holds |

- Popping or peeking an empty structure: a defined result is needed,
  either a refused call with a clear error (`[]S_IGNAL`) or an
  explicit `(s, found?, x)` form; which one is
  X_eTaL-data-structures' choice, stated on the page.
- Laws (this repository's tests will check them): pushing `x1 ... xn`
  onto the empty queue and popping n times yields `x1 ... xn` (FIFO);
  for the stack, `xn ... x1` (LIFO); `p_eek` after `p_ush x` on an empty
  structure is x; `s_ize` goes up by one per push and down by one per
  pop; `q:i_tems` after pushes equals the pushed vector (queue).
- Cost: amortized constant time per operation is what the algorithms
  assume (BFS is O(V + E) only then); the page states the real cost at
  the pinned X_eTaL, measured (this repository's audit,
  `docs/audit.md`, measures the cost of `a_mend` in a loop and the
  recursion depth X_eTaL allows, both of which bound what a value-based
  queue can promise).
- Accepted when: the laws pass in X_eTaL-data-structures' own tests and
  in a test here importing it at the pin.

### DS2. Binary heap / priority queue (recommended alias `pq:`)

| Operation | Meaning |
| --------- | ------- |
| `e_mpty @` | the empty queue |
| `h pq:i_nsert (p, x)` | item x (Int) with priority p (Float) added |
| `pq:p_opMin h` | `(h2, p, x)`: an item of least priority, its priority, and the rest |
| `pq:p_eekMin h` | `(p, x)` without removing it |
| `pq:s_ize h`, `pq:e_mpty? h` | how many items; whether there are none |
| `pq:f_romPairs (ps, xs)` | a queue built from vectors of priorities and items (heapify, O(n)) |
| `pq:v_alid? h` | the heap property holds |

- Ties: an item of least priority, any one of the tied; the page says
  which (insertion order is preferred, for repeatable traces).
- Decrease-key is not required: Dijkstra here will use lazy deletion
  (re-insert, skip stale pops). If X_eTaL-data-structures offers
  `pq:d_ecrease`, Saga 3 will show both.
- A max variant may be the same library with negated priorities; no
  separate ask.
- Laws: popping every item yields nondecreasing priorities; the
  multiset of popped items equals the inserted one; `pq:v_alid?` holds
  after every operation.
- Accepted when: as DS1.

### DS3. Union-find (recommended alias `uf:`)

| Operation | Meaning |
| --------- | ------- |
| `uf:n_ew n` | n singleton sets, elements 1 to n |
| `uf:f_ind (u, x)` | `(u2, r)`: x's representative, and the structure after path compression |
| `u uf:u_nion (x, y)` | the sets of x and y merged (by rank or size) |
| `uf:s_ame? (u, x, y)` | whether x and y are in one set |
| `uf:c_ount u` | how many sets |
| `uf:s_ets u` | each element's representative, an Int vector (for tests and drawing) |

- Laws: `s_ame?` is reflexive, symmetric and transitive; after
  `u_nion (x, y)`, `s_ame? (x, y)`; `c_ount` drops by one per union of
  two different sets and is unchanged otherwise; `f_ind` never changes
  which sets exist, only the representation.
- Accepted when: as DS1.

### DS4. Graph representations and conversions (recommended alias `gr:`)

Vertices are 1 to n; edges directed, an undirected graph as both
directions; weights Float.

| Operation | Meaning |
| --------- | ------- |
| `gr:f_romEdges (n, from, to)` | a graph from an edge list (Int vectors) |
| `gr:f_romWeighted (n, from, to, w)` | the same with weights |
| `g gr:n_eighbors v` | v's successors, an Int vector, in a stated order |
| `g gr:w_eights v` | the weights of those edges, in the same order |
| `gr:c_sr g` | `(offsets, targets)`: the compressed sparse row form, offsets of length n + 1 |
| `gr:m_atrix g` | the Bool adjacency matrix (as X_eTaL-libraries' Graphs builds it) |
| `gr:e_dges g` | `(from, to)` back as an edge list |
| `gr:v_alid? g` | every endpoint is a vertex; offsets nondecreasing and ending at the edge count |

- The adjacency matrix must agree with X_eTaL-libraries' Graphs
  `a_djacency` for the same edges, so the frontier BFS (matrix) and
  the queue BFS (lists) can be compared on one graph (research 6.2).
- Laws: `gr:e_dges gr:f_romEdges (n, f, t)` is `(f, t)` up to the
  stated order; the matrix has a 1 exactly at each edge; `n_eighbors`
  equals the CSR slice.
- Accepted when: as DS1.

### DS5. The shared trace shape and visualizer components

The research puts the shared explorer infrastructure in
X_eTaL-data-structures first and has this repository consume it
through the pin (research section 9.3).

- What: (a) an agreed trace shape for what an X_eTaL algorithm
  returns to be replayed: states (one row per step), named counters,
  and optionally the step's source span and an explanation string
  (research 8.2's `TraceEvent`, as X_eTaL values first); (b) the Rust
  crates that read it in the browser (the X_eTaL embedding, the
  playback controls, and visualizers: bar chart, array cells, grid,
  node-link), consumable by path from the pinned clone.
- This repository's proposal, from Saga 1's traced variants (plan A4):
  a traced function returns `(result, states, counts)`, `states` a
  matrix with one row per step, `counts` an Int vector whose meaning
  the library's page lists (comparisons, swaps, ...). Saga 1 step 4's
  page reads exactly that.
- Accepted when: both repositories' pages read the same shape and this
  repository's page uses the shared crates instead of its own.
