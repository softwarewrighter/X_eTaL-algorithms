# Sorting

The elementary sorts written out: bubble sort (stopping after a pass
with no swap), selection sort, insertion sort and Shell sort as the
textbook loops, each also traced (a state per step, comparison and
swap counts) and keyed (items carried along with their keys, to show
which sorts are stable); the rank sort, the array form, placing every
item at once; and the properties a sort's output has.

```
"so:" u_se< "Sorting"
so:i_nsertion 5 2 4 6 1 3                   # 1 2 3 4 5 6
(w, states, counts) := so:b_ubbleTrace 5 4 3 2 1
counts                                      # 10 10: comparisons, swaps
so:s_electionBy (2 2 1, "abc")              # (1 2 2, cba): not stable
```

Live: [the Sorting page](https://softwarewrighter.github.io/X_eTaL-algorithms/sorting/)
(type numbers: watch each sort, step by step, with its counts).

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the library, `Sorting.xtl` |
| [`docs/`](docs/README.md) | the reference: every function, its type, examples, laws, limits |
| [`demos/`](demos/) | `bars.xtl`: each sort's states drawn as bars, the worst case, stability |
| [`tests/`](tests/) | reg-rs baselines: basics, the laws (seeded random inputs; the built-ins `s_ort` and `g_rade` as oracles), the pinned export types (`types.rgt`) and the demo |

```bash
just demo Sorting           # run its demo
just run Sorting            # run its test programs
just test-lib Sorting       # check every baseline
```
