# Prefix

Prefix operations, written out: the running total that X_eTaL computes
in one scan (`'+ s_\ v`), shown as the textbook loop, its exclusive
and suffix forms, its inverse (differences), what a prefix table
answers (range sums, range updates by a difference array), and the two
classic parallel scans, Hillis-Steele and Blelloch, level by level
with their work counted.

```
"px:" u_se< "Prefix"
px:r_angeSums (3 1 4 1 5 9 2 6, 1 3, 8 5)     # 31 10
(sums, levels, counts) := px:h_illisSteele 3 1 4 1 5 9 2 6
```

Live: [the Prefix page](https://softwarewrighter.github.io/X_eTaL-algorithms/prefix/)
(type your own numbers).

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the library, `Prefix.xtl` |
| [`docs/`](docs/README.md) | the reference: every function, its type, examples, laws, costs |
| [`demos/`](demos/) | `scans.xtl`: the scans, a prefix table's answers, both parallel scans |
| [`tests/`](tests/) | reg-rs baselines: basics, the laws (on seeded random vectors, against the built-in scan), the pinned export types (`types.rgt`) and the demo |

```bash
just demo Prefix        # run its demo
just run Prefix         # run its test programs
just test-lib Prefix    # check every baseline
```
