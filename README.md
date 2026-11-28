# X_eTaL-algorithms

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

## Libraries

None yet: the first ones are on the way (see Status).

| Library | Alias | What |
| ------- | ----- | ---- |
| Processes (planned) | `pc:` | factorial and Fibonacci as computational processes: recursive, iterative, array reduction, tree recursion |
| Prefix (planned) | `px:` | prefix and suffix scans, differences, difference arrays, Hillis-Steele and Blelloch scans |
| Bisect (planned) | `bi:` | linear and binary search, lower and upper bounds, exponential and interpolation search |
| FixedPoint (planned) | `fx:` | fixed points, average damping, half-interval and Newton's methods |
| Sorting (planned) | `so:` | elementary and advanced sorts written out, with traces and counts |
| Windows (planned) | `wi:` | sliding windows, moving aggregates, two pointers, maximum subarray |

## Status

Early: the repository is set up and the first saga is planned.
[`docs/plan.md`](docs/plan.md) has the architecture decisions and the
roadmap; [`docs/xetal-asks.md`](docs/xetal-asks.md) is what this
repository needs from X_eTaL, and
[`docs/xetal-data-structures-asks.md`](docs/xetal-data-structures-asks.md)
what it needs from X_eTaL-data-structures. A live page (Rust, Yew and WASM
running X_eTaL in the browser, on GitHub Pages) comes right after the
first library, and grows with each library after it.

## How this fits

| Repository | What |
| ---------- | ---- |
| [X_eTaL](https://github.com/softwarewrighter/X_eTaL) | the language: core, macros, types |
| [X_eTaL-libraries](https://github.com/softwarewrighter/X_eTaL-libraries) | reusable X_eTaL libraries (this repository uses its Check, Numbers, Search, Lists and Graphs) |
| [X_eTaL-data-structures](https://github.com/softwarewrighter/X_eTaL-data-structures) | reusable data structures: queues, heaps, trees, graphs |
| **X_eTaL-algorithms** | **algorithms: several implementations each, their laws, their traces** |

Dependencies point one way: X_eTaL-algorithms may depend on
X_eTaL-data-structures, never the other way, and both depend on
X_eTaL and X_eTaL-libraries.

## Layout

| Path | What |
| ---- | ---- |
| `libs/<Name>/` | one library each: `src/` (the `.xtl`), `tests/` (reg-rs baselines), `docs/README.md` (its reference), `demos/` |
| `docs/` | the plan, the asks, the archival research (`research.pdf`) |
| `scripts/` | the tasks behind `just` |
| `templates/Library/` | the skeleton `just new-lib` copies |

## Build and test

X_eTaL and X_eTaL-libraries are used at known-good commits
(`XETAL_COMMIT`, `LIBRARIES_COMMIT`): `just xetal` clones X_eTaL into
`work/xetal` and builds `bin/xetal`, `just libraries` clones
X_eTaL-libraries into `work/libraries`. Neither copy is tracked.

```bash
just                 # list the tasks
just xetal           # get and build xetal at XETAL_COMMIT
just eval "'+ s_\ 3 1 4 1 5 9"
just test            # every library's reg-rs baselines
just gate            # the pre-commit gate: tests, spelling, markdown
```

Needs: Rust (cargo), [just](https://github.com/casey/just),
[uv](https://github.com/astral-sh/uv), reg-rs and
sw-markdown-checker.

## Copyright

Copyright (c) 2026 Michael A Wright

## License

MIT. See [`LICENSE`](LICENSE) and [`COPYRIGHT`](COPYRIGHT).
