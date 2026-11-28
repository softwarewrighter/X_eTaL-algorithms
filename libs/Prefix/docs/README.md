# Prefix

Prefix operations, written out. In X_eTaL the running total of `v` is
one scan, `'+ s_\ v`; this library shows what that scan is and what it
is good for: the textbook loop that carries a total, the exclusive and
suffix forms, the inverse, the questions a prefix table answers in
constant time, and the two classic parallel scans with their work and
depth counted, the bridge to GPU and FPGA execution.

```
"px:" u_se< "Prefix"
```

Put each library's `src/` directory on `XETAL_PATH` (`scripts/xt`
does; see the [README](../../../README.md)); `px:` is the recommended
alias. Live: [the Prefix page](https://softwarewrighter.github.io/X_eTaL-algorithms/prefix/).

## Functions

### The scan and its relatives

| Function | Type | What |
| -------- | ---- | ---- |
| `px:s_umsLoop v` | `Num a => a -> a` | the inclusive prefix sums by the textbook loop: a running total carried along by recursion, each total appended |
| `px:s_ums v` | `Num a => a -> a` | the same as the array form, `'+ s_\ v` |
| `px:e_xclusive v` | `Num a => a -> a` | the sum of the items before each: 0 first, the grand total left out |
| `px:s_uffix v` | `Num a => a -> a` | the sum of each item and all after it |
| `px:p_roducts v` | `Num a => a -> a` | the running products |
| `px:r_unMax v`, `px:r_unMin v` | `Num a => a -> a` | the running maximum and minimum |
| `px:d_ifferences v` | `Num a => a -> a` | the first item, then each item minus the one before: the inverse of the prefix sum |

### What a prefix table answers

| Function | Type | What |
| -------- | ---- | ---- |
| `px:p_refixTable v` | `Num a => a -> a` | 0 then the inclusive sums, n + 1 numbers |
| `px:r_angeSums (v, lo, hi)` | `Num a => (a, Int, Int) -> a` | the sum of v over each range lo to hi (vectors of 1-origin, inclusive bounds), all at once: O(n) to build the table, O(1) a query |
| `px:r_angeAdd (n, lo, hi, x)` | `(Num a, Truthy a) => (Int, Int, Int, a) -> a` | n zeros with x(k) added over lo(k) to hi(k) for every k, by a difference array: +x at the start, -x after the end, one prefix sum; O(n + k) however long the ranges |

### Parallel scans, traced

Each returns `(result, states, counts)`, the trace shape agreed with
X_eTaL-data-structures: `states` one row per level (the input first),
`counts` (additions, levels).

| Function | Type | What |
| -------- | ---- | ---- |
| `px:h_illisSteele v` | `Num a => a -> (a, a, Int)` | the inclusive scan: at level k every item adds the one 2^(k-1) places before it, all at once; ceiling(log2 n) levels, the sum of n - d additions (about n log2 n) |
| `px:b_lelloch v` | `Num a => a -> (a, a, Int)` | the exclusive scan, work-efficient: v padded with zeros to m, a power of 2; an up-sweep of partial sums, the last set to 0, a down-sweep; 2 (m - 1) additions in 2 log2 m levels |

## Examples

From `../tests/basics.xtl`:

```
      v := 3 1 4 1 5 9 2 6
      px:s_umsLoop v
3 4 8 9 14 23 25 31
      px:e_xclusive v
0 3 4 8 9 14 23 25
      px:s_uffix v
31 28 27 23 22 17 8 6
      px:r_angeSums (v, 1 3 2, 8 5 2)
31 10 1
      px:r_angeAdd (8, 2 4, 5 8, 10 1)
0 10 10 11 11 1 1 1
      (hs, hsStates, hsCounts) := px:h_illisSteele v
      hsStates
3 1 4 1  5  9  2  6
3 4 5 5  6 14 11  8
3 4 8 9 11 19 17 22
3 4 8 9 14 23 25 31
      hsCounts
17 3
      (bl, blStates, blCounts) := px:b_lelloch v
      blCounts
14 6
```

## Laws

Checked in `../tests/laws.xtl` (7 checks) on seeded random vectors of
every length from 1 to 40:

- the textbook loop, the array form, Hillis-Steele, Blelloch plus the
  input, and the exclusive scan plus the input all equal the built-in
  `'+ s_\` (the oracle);
- differences undo the prefix sums and the prefix sums undo the
  differences;
- the first suffix sum is the total;
- 30 random range sums equal each range summed directly, and 30 random
  range updates equal the updates added one by one;
- Hillis-Steele does the sum of n - d additions over d = 1, 2, 4, ...
  below n, in ceiling(log2 n) levels; Blelloch does 2 (m - 1) additions
  in 2 log2 m levels, m the padded length.

## Costs

| Function | Additions | Levels (parallel steps) | At the pinned X_eTaL |
| -------- | --------- | ----------------------- | -------------------- |
| `s_umsLoop` | n | n (sequential) | each append copies the output (ask X1), so the loop costs O(n^2) in time; one stack frame per item |
| `s_ums`, `e_xclusive`, `s_uffix` | n | one built-in scan | O(n) |
| `h_illisSteele` | about n log2 n | ceiling(log2 n) | each level is whole-array arithmetic: O(n) a level |
| `b_lelloch` | 2 (m - 1) | 2 log2 m | each level an `a_mend` of the padded vector: O(m) a level |

Additions and levels are the algorithms' own costs, what a GPU would
pay; the last column is what X_eTaL pays today, where every array
update copies (ask X1 in [`docs/xetal-asks.md`](../../../docs/xetal-asks.md),
[`docs/audit.md`](../../../docs/audit.md) A3).

## Demos

- [`demos/scans.xtl`](../demos/scans.xtl): one scan four ways, range
  sums and updates from a prefix table, both parallel scans level by
  level with their counts.

## Provenance

Written for X_eTaL-algorithms. Hillis and Steele's scan (1986) and
Blelloch's work-efficient scan (1990) are standard; the code and
explanations here are original.
