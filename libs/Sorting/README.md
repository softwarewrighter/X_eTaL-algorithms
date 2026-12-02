# Sorting

Sorting algorithms written out: bubble (stopping after a pass with no
swap), selection, insertion and Shell sort; merge sort (functional,
top-down on index ranges, bottom-up); quicksort (by masks, and Lomuto's
in place), quickselect and top-k; heapsort in its own heap vector;
counting, radix and bucket sort. Most are also traced (a state per
step, comparison and swap or move counts) and several keyed (items
carried along with their keys, to show which sorts are stable); the
rank sort places every item at once; and the properties a sort's
output has.

```
"so:" u_se< "Sorting"
so:i_nsertion 5 2 4 6 1 3                   # 1 2 3 4 5 6
(w, states, counts) := so:b_ubbleTrace 5 4 3 2 1
counts                                      # 10 10: comparisons, swaps
so:s_electionBy (2 2 1, "abc")              # (1 2 2, cba): not stable
3 so:t_opK 5 2 4 6 1 3 2                    # 6 5 4
```

Live: [the Sorting page](https://softwarewrighter.github.io/X_eTaL-algorithms/sorting/)
(type numbers: watch each sort, step by step, with its counts).

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the library, `Sorting.xtl` |
| [`docs/`](docs/README.md) | the reference: every function, its type, examples, laws, limits |
| [`demos/`](demos/) | `bars.xtl` and `advanced.xtl`: each sort's states drawn as bars; `compare.xtl`: every sort's counts on random, sorted and reversed input |
| [`tests/`](tests/) | reg-rs baselines: basics and advanced, the laws of both (seeded random inputs; the built-ins `s_ort` and `g_rade` and X_eTaL-libraries' Search as oracles), three refusals, the pinned export types (`types.rgt`) and the demos |

```bash
just demo Sorting           # run its demo
just run Sorting            # run its test programs
just test-lib Sorting       # check every baseline
```
