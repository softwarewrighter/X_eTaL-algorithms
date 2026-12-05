# X_eTaL algorithms

<img src="images/modern-xetal-logo.jpg" alt="X_eTaL" width="130">

<p align="center">
  <b><a href="https://softwarewrighter.github.io/X_eTaL-algorithms/">The live algorithm explorer</a></b>
  -- every library's page running X_eTaL in your browser (WebAssembly)
</p>

Algorithms in [X_eTaL](https://github.com/softwarewrighter/X_eTaL),
the eXperimental Extensible Typed Array Language: the classic
computer-science algorithms written three ways side by side, the
textbook way, the functional way and the array way, as X_eTaL
libraries other programs can import.

```
  textbook     a loop: compare, swap, repeat        explicit state, one step at a time
  functional   recursion over immutable values      the process as SICP describes it
  array        the whole array at once              masks, scans, grades, tables
```

Each algorithm is checked against its laws (a sort's output is ordered
and a permutation of its input; differences undo a prefix sum) and
against the other implementations, and a traced variant returns every
state it passed through and what it counted (comparisons, swaps,
probes), so its execution can be replayed and drawn.

## Start here

**X_eTaL** asks what an APL-family array language would look like if
it were designed today: whole-array programming and terse composition
as in APL, J and BQN, but with inferred static types and typed
functional composition from Haskell, explicit, checked interfaces in
the spirit of Rust, and plain ASCII source (`'+ r_/ v`) drawn as
readable typography.

Algorithms are a good test of that: the way they are usually taught
is a loop over one item at a time, and an array language invites a
different way of thinking. A running total is a scan (`'+ s_\ v`), a
search is a mask or a count (`'+ r_/ v < x` is where `x` would go in a
sorted `v`), a breadth-first search is a frontier vector multiplied by
an adjacency matrix. This repository shows both ways for each
algorithm and says when the array way is simpler, faster, or merely
shorter.

**The ecosystem**, one question per repository:

| Repository | What it holds | Live |
| ---------- | ------------- | ---- |
| [X_eTaL](https://github.com/softwarewrighter/X_eTaL) | the language: interpreter, REPL, editor, notebook, browser playground | [playground](https://softwarewrighter.github.io/X_eTaL/) |
| [X_eTaL-demos](https://github.com/softwarewrighter/X_eTaL-demos) | visual array and scientific programs | [catalog](https://softwarewrighter.github.io/X_eTaL-demos/) |
| [X_eTaL-libraries](https://github.com/softwarewrighter/X_eTaL-libraries) | reusable `.xtl` libraries and `.xtlm` macro libraries | [libraries](https://softwarewrighter.github.io/X_eTaL-libraries/) |
| [X_eTaL-data-structures](https://github.com/softwarewrighter/X_eTaL-data-structures) | reusable data structures: queues, heaps, trees, graphs | [catalog](https://softwarewrighter.github.io/X_eTaL-data-structures/) |
| [X_eTaL-algorithms](https://github.com/softwarewrighter/X_eTaL-algorithms) (here) | algorithms: several implementations each, their laws, their traces | [explorer](https://softwarewrighter.github.io/X_eTaL-algorithms/) |

## Libraries

| Library | Alias | What |
| ------- | ----- | ---- |
| [Processes](libs/Processes/README.md) ([live](https://softwarewrighter.github.io/X_eTaL-algorithms/processes/)) | `pc:` | factorial and Fibonacci as computational processes: linear recursive, iterative, by `p_ower`, as arrays, tree recursion, fast doubling; the recursive process's expansion, the iterative one's state table and the tree's call counts as data |
| [Prefix](libs/Prefix/README.md) ([live](https://softwarewrighter.github.io/X_eTaL-algorithms/prefix/)) | `px:` | the running total written out: the textbook loop, exclusive and suffix scans, differences, range sums and range updates from a prefix table, Hillis-Steele and Blelloch scans level by level with their work counted |
| [Bisect](libs/Bisect/README.md) ([live](https://softwarewrighter.github.io/X_eTaL-algorithms/bisect/)) | `bi:` | searching written out: linear search, binary search with every probe, lower and upper bounds (and as one whole-array count), every query at once, exponential and interpolation search |
| [FixedPoint](libs/FixedPoint/README.md) ([live](https://softwarewrighter.github.io/X_eTaL-algorithms/fixed-point/)) | `fx:` | functions as arguments (SICP 1.3): fixed points to a tolerance with their trace, average damping, Newton's method, the half-interval method; square and cube roots and the golden ratio |
| [Sorting](libs/Sorting/README.md) ([live](https://softwarewrighter.github.io/X_eTaL-algorithms/sorting/)) | `so:` | sorts written out: bubble, selection, insertion and Shell sort; merge sort (functional, on index ranges, bottom-up), quicksort (by masks, Lomuto), heapsort, counting, radix and bucket sort; quickselect and top-k; each traced (a state per step, comparisons and swaps or moves) and several keyed (stable or not); every sort's counts side by side |
| [Windows](libs/Windows/README.md) ([live](https://softwarewrighter.github.io/X_eTaL-algorithms/windows/)) | `wi:` | windows and pointers: moving sums three ways, the sliding maximum by a monotonic deque (X_eTaL-data-structures' Deque) beside `n_wise`, the maximum subarray (Kadane, two scans), two pointers (pair sum, palindromes, partitioning), the longest run under a bound, three-sum; each textbook form beside its array form |

## Status

Early: the first saga (foundations) is complete, six libraries done and live: Processes, Prefix, Bisect, FixedPoint, Sorting and Windows. Processes is done (its laws checked against
X_eTaL-libraries' Combinatorics and Numbers) and
[live](https://softwarewrighter.github.io/X_eTaL-algorithms/processes/):
choose n and see the recursive process's expansion, the iterative
process's state table and the tree recursion's repeated work, every
value computed by the pinned X_eTaL in the browser. Prefix's page takes
your own numbers and shows both parallel scans level by level;
Bisect's draws every probe of a binary search over numbers you type;
FixedPoint's finds a square root four ways and shows why damping
matters; Sorting's steps eight sorts through your numbers side by side,
with their counts and which are stable; Windows' draws the deque of a
sliding maximum step by step. The
next saga is dynamic programming and strings (edit distance, longest
subsequences, knapsack, string search), each library with its page.
[`docs/plan.md`](docs/plan.md) has the architecture decisions and the
roadmap; [`docs/xetal-asks.md`](docs/xetal-asks.md) is what this
repository needs from X_eTaL, and
[`docs/xetal-data-structures-asks.md`](docs/xetal-data-structures-asks.md)
what it needs from [X_eTaL-data-structures](https://github.com/softwarewrighter/X_eTaL-data-structures).

## How this fits

Dependencies point one way: X_eTaL-algorithms may depend on
[X_eTaL-data-structures](https://github.com/softwarewrighter/X_eTaL-data-structures) (in a checkout beside this one,
`../X_eTaL-data-structures`), never the other way, and both depend on
X_eTaL and X_eTaL-libraries. It is used at a pinned commit
(`DATA_STRUCTURES_COMMIT`) through its libraries' exported functions
only, on the terms in
[`docs/xetal-data-structures-asks.md`](docs/xetal-data-structures-asks.md)
(contract C1-C10); Windows imports its Deque.

## Layout

| Path | What |
| ---- | ---- |
| `libs/<Name>/` | one library each: `src/` (the `.xtl`), `tests/` (reg-rs baselines), `docs/README.md` (its reference), `demos/` |
| `docs/` | the plan, the asks, the audit, the archival research (`research.pdf`, `research2.pdf`) |
| `images/` | the logo and favicon |
| `scripts/` | the tasks behind `just` |
| `templates/Library/` | the skeleton `just new-lib` copies |
| `site/` | the live site: a Rust/Yew app on WebAssembly running the pinned X_eTaL and the libraries (`just pages` builds it into `pages/`, not tracked; `just publish` makes it the `gh-pages` branch) |

## Build and test

X_eTaL, X_eTaL-libraries and X_eTaL-data-structures are used at
known-good commits (`XETAL_COMMIT`, `LIBRARIES_COMMIT`,
`DATA_STRUCTURES_COMMIT`): `just xetal` clones X_eTaL into
`work/xetal` and builds `bin/xetal`, `just libraries` clones
X_eTaL-libraries into `work/libraries`, `just data-structures` clones
X_eTaL-data-structures into `work/data-structures`. No copy is tracked.

```
"pc:" u_se< "Processes"
m_ix pc:f_actExpansion 4      # f 4 / 4 * f 3 / ... / 4 * 6 / 24
pc:f_actTable 4               # the iterative process: (counter, product) per step
```

```bash
just                 # list the tasks
just xetal           # get and build xetal at XETAL_COMMIT
just eval "'+ s_\ 3 1 4 1 5 9"
just test            # every library's reg-rs baselines
just gate            # the pre-commit gate: tests, site, browser check, spelling, markdown
just pages           # build the live site into pages/
just serve           # one page's app at http://127.0.0.1:8492/ (this repository's port)
just publish         # publish pages/ as the gh-pages branch
just check-live      # the published pages, in headless Chrome
```

Needs: Rust (cargo, the wasm32-unknown-unknown target),
[trunk](https://trunkrs.dev), Google Chrome (the browser check), [just](https://github.com/casey/just),
[uv](https://github.com/astral-sh/uv), reg-rs and
sw-markdown-checker.

## Documentation

- [`docs/plan.md`](docs/plan.md) -- architecture decisions, the
  research's catalog mapped to sagas, the roadmap
- [`docs/xetal-asks.md`](docs/xetal-asks.md) -- features and fixes
  this repository needs from X_eTaL
- [`docs/xetal-data-structures-asks.md`](docs/xetal-data-structures-asks.md)
  -- what it needs from [X_eTaL-data-structures](https://github.com/softwarewrighter/X_eTaL-data-structures), and the terms of
  that dependency
- [`CHANGES.md`](CHANGES.md) -- every commit, newest first
- `docs/research.pdf`, `docs/research2.pdf` -- the archival design
  conversations (the plan; keeping X_eTaL to scalars, arrays and tuples)
- [`CLAUDE.md`](CLAUDE.md) (also `AGENTS.md`) -- the agent workflow
  (agentrail sagas) and rules

## Development

Development is tracked with agentrail sagas, as in X_eTaL: `agentrail
status` shows the current step, `agentrail next` its instructions.
Every step ends with the gate passing, docs updated, a commit to `main`
and a push.

## Related Projects

- [X_eTaL](https://github.com/softwarewrighter/X_eTaL) -- the language
  ([try it live](https://softwarewrighter.github.io/X_eTaL/))
- [X_eTaL-data-structures](https://github.com/softwarewrighter/X_eTaL-data-structures)
  -- the sibling repository of reusable data structures (queues, heaps,
  union-find, graphs) these algorithms will build on
- [X_eTaL-demos](https://github.com/softwarewrighter/X_eTaL-demos) --
  visual array programs ([live](https://softwarewrighter.github.io/X_eTaL-demos/))
- [sw-mlpl](https://github.com/sw-ml-study/sw-mlpl) -- Software
  Wrighter's Machine Learning Programming Language, a Rust array
  language inspired by APL, APL2, J, and BQN.
- [sw-apl](https://github.com/sw-vibe-coding/sw-apl) -- a clean-room
  APL interpreter in Rust modeled on APL\360 and IBM 5100 APL.

## Links

- Blog: [Software Wrighter Lab](https://software-wrighter-lab.github.io/)
- Discord: [Join the community](https://discord.com/invite/Ctzk5uHggZ)
- YouTube: [Software Wrighter](https://www.youtube.com/@SoftwareWrighter)

## Copyright

Copyright (c) 2026 Michael A Wright

## License

MIT. See [`LICENSE`](LICENSE) and [`COPYRIGHT`](COPYRIGHT).
