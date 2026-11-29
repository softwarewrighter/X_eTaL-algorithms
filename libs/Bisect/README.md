# Bisect

Searching, written out: linear search three ways, binary search
iterative and recursive with every probe it makes, the lower and
upper bounds (and the same bound as one whole-array count), every
query at once, and exponential and interpolation search with their
probe counts.

```
"bi:" u_se< "Bisect"
10 20 20 30 bi:l_ower 20          # 2: where 20 goes, before its equals
(p, probes, counts) := (10 * r_ange 1000) bi:b_inaryTrace 7300
```

Live: [the Bisect page](https://softwarewrighter.github.io/X_eTaL-algorithms/bisect/)
(type your own numbers and query).

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the library, `Bisect.xtl` |
| [`docs/`](docs/README.md) | the reference: every function, its type, examples, laws, costs |
| [`demos/`](demos/) | `search.xtl`: one question asked four ways |
| [`tests/`](tests/) | reg-rs baselines: basics, the laws (seeded random inputs; X_eTaL-libraries' Search and Lists as oracles), the pinned export types (`types.rgt`) and the demo |

```bash
just demo Bisect        # run its demo
just run Bisect         # run its test programs
just test-lib Bisect    # check every baseline
```
