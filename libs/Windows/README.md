# Windows

Windows and pointers over a vector, written out, each textbook form
beside its array form: moving sums (the sliding loop, a prefix table,
`n_wise`) and means; the sliding maximum by a monotonic deque (X_eTaL-data-structures'
Deque) beside `n_wise`; the maximum subarray (Kadane's loop, two
scans); two pointers (a pair summing to a target, palindromes,
partitioning); the longest run under a bound (a sliding window, a
table); three-sum (two pointers, an n^3 table).

```
"wi:" u_se< "Windows"
3 wi:m_axes 1 3 -1 -3 5 3 6 7               # 3 3 5 5 6 7
wi:k_adane -2 1 -3 4 -1 2 1 -5 4            # (6, 4, 7): sum, first, last
1 2 4 7 11 15 wi:p_airSum 15                # 3 5
```

Live: [the Windows page](https://softwarewrighter.github.io/X_eTaL-algorithms/windows/)
(type numbers and a window: the deque, Kadane's run and the pointers,
step by step).

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the library, `Windows.xtl` (imports Deque from X_eTaL-data-structures) |
| [`docs/`](docs/README.md) | the reference: every function, its type, examples, laws, limits |
| [`demos/`](demos/) | `windows.xtl`: a fortnight of readings through windows and pointers |
| [`tests/`](tests/) | reg-rs baselines: basics, the laws (seeded random inputs; X_eTaL-libraries' Lists `w_indows` and `m_ovingMean` as oracles), three refusals, the pinned export types (`types.rgt`) and the demo |

```bash
just demo Windows           # run its demo
just run Windows            # run its test programs
just test-lib Windows       # check every baseline
```
