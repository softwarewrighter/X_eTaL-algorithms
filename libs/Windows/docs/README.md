# Windows

Many algorithms look at a vector through a window, a run of
consecutive items, or through two positions that move toward each
other. Each is written out here as the textbook loop (guarded
recursion carrying its state) beside the array form, which computes
every window at once from a table or a scan. The laws check that each
pair agrees, with X_eTaL-libraries' Lists (`w_indows`, `m_ovingMean`)
as the independent oracle.

```
"wi:" u_se< "Windows"
```

Put each library's `src/` directory on `XETAL_PATH` (`scripts/xt`
does; see the [README](../../../README.md)); `wi:` is the recommended
alias. Live: [the Windows page](https://softwarewrighter.github.io/X_eTaL-algorithms/windows/).

The sliding maximum keeps a deque of positions in
X_eTaL-data-structures' Deque, imported by the library (`"dq:" u_se<
"Deque"`) at the pinned `DATA_STRUCTURES_COMMIT` and used only through
its exported functions (`dq:e_mpty`, `dq:p_ushBack`, `dq:p_opBack`,
`dq:p_opFront`, `dq:p_eekBack`, `dq:p_eekFront`, `dq:i_tems`;
contract C2 in [`docs/xetal-data-structures-asks.md`](../../../docs/xetal-data-structures-asks.md)).

Positions are 1-origin. A window length k must be from 1 to n
(`error[range]`).

## Functions

### Fixed windows

| Function | Type | What |
| -------- | ---- | ---- |
| `k wi:s_umsLoop v` | `Num a => Int -> a -> a` | every window's sum by the textbook loop: the first window's sum, then add the item entering and subtract the one leaving; n operations |
| `k wi:s_ums v` | `Num a => Int -> a -> a` | the same from a prefix table: the running total with a 0 in front, each sum a difference of two totals |
| `k wi:s_umsNwise v` | `Num a => Int -> a -> a` | the same by the built-in window reduction, `k '+ n_wise v` |
| `k wi:m_eans v` | `Num a => Int -> a -> Float` | every window's mean |
| `k wi:m_axesNwise v` | `Num a => Int -> a -> a` | every window's largest, by `k 'm_ax n_wise v`: n k comparisons |
| `k wi:m_axes v` | `Ord a => Int -> a -> a` | every window's largest by a monotonic deque of positions: n pushes, at most n pops |
| `k wi:m_axesTrace v` | `Ord a => Int -> a -> (a, Int, Int)` | traced: (the maxima, a state per item (its position, then the deque's positions front first, 0 for none), (pushes, pops)) |
| `k wi:m_ins v` | `Num a => Int -> a -> a` | every window's least: the maxima of the items negated |

### The maximum subarray

| Function | Type | What |
| -------- | ---- | ---- |
| `wi:k_adane v` | `Num a => a -> (a, Int, Int)` | Kadane's loop: (the largest sum of a run of one or more items, its first and last positions); the best run ending at each item is the item, or it added to the best run ending before |
| `wi:k_adaneTrace v` | `Num a => a -> ((a, Int, Int), a, Int)` | traced: a state per item (the best sum ending there, the best so far), (items) |
| `wi:m_axSubarrayScan v` | `Num a => a -> a` | the sum by two scans: running totals, and the least total before each position |

An empty vector is refused, `error[empty]`.

### Two pointers

| Function | Type | What |
| -------- | ---- | ---- |
| `v wi:p_airSum t` | `Num a => a -> a -> Int` | positions i < j of two items of the ascending v summing to t (0 0 if none): pointers at both ends, the left one moves right when the sum is too small, the right one left when too large; at most n - 1 steps |
| `v wi:p_airSumTrace t` | `Num a => a -> a -> (Int, Int, Int)` | traced: (pair, a state (i, j) per step, (steps)) |
| `v wi:p_airSumTable t` | `Num a => a -> a -> Int` | the array form: every pair's sum in one table, the first pair i < j summing to t; any order of v |
| `wi:p_alindrome? s` | `Eq a => a -> Int` | whether s reads the same backward, by pointers moving in from the ends |
| `wi:p_alindromeArray? s` | `a -> Int` | the array form: `s m_atch r_ev s` |
| `p wi:p_artition v` | `Ord a => a -> a -> (a, Int, Int)` | the items below p moved to the front in place by pointers from both ends: (vector, how many are below p, swaps); not stable |
| `p wi:p_artitionArray v` | `Ord a => a -> a -> (a, Int)` | the array form by two masks: (vector, how many below); stable |

### Variable windows and three-sum

| Function | Type | What |
| -------- | ---- | ---- |
| `m wi:l_ongestUnder v` | `Num a => a -> a -> (Int, Int)` | the longest run whose sum is at most m, items 0 or more (`error[negative]` otherwise): (length, first position; 0 0 if none). The window grows on the right and shrinks on the left; each item enters once and leaves once |
| `m wi:l_ongestUnderTable v` | `Num a => a -> a -> Int` | the length from a table of every run's sum (running-total differences); n^2 sums, any items |
| `t wi:t_hreeSum v` | `Num a => a -> a -> a` | every distinct triple of items (three positions) summing to t, one ascending row each, rows ascending: sort, then for each distinct first item two pointers over the rest |
| `t wi:t_hreeSumSteps v` | `Num a => a -> a -> Int` | the pointer steps it takes |
| `t wi:t_hreeSumTable v` | `Num a => a -> a -> a` | the array form: every triple's sum in an n^3 table, positions i < j < k where it is t, repeats removed |

(Some pinned types are more general than shown, `Num b` for counts and
answers; they are Ints.)

## Examples

From `../tests/basics.xtl`:

```
      3 wi:m_axes 1 3 -1 -3 5 3 6 7
3 3 5 5 6 7
      (mx, mxRows, mxCounts) := 3 wi:m_axesTrace 1 3 -1 -3 5 3 6 7
      mxRows
1 1 0 0
2 2 0 0
3 2 3 0
4 2 3 4
5 5 0 0
6 5 6 0
7 7 0 0
8 8 0 0
      mxCounts
8 7
      wi:k_adane -2 1 -3 4 -1 2 1 -5 4
(6, 4, 7)
      (pp, pRows, pCounts) := 1 2 4 7 11 15 wi:p_airSumTrace 15
      pRows
1 6
1 5
2 5
3 5
      5 wi:p_artition 7 2 9 1 5 3 8
(3 2 1 9 5 7 8, 3, 2)
      7 wi:l_ongestUnder 2 1 5 1 1 1 3 1
(5, 4)
      0 wi:t_hreeSum -1 0 1 2 -1 -4
-1 -1 2
-1  0 1
```

In the deque's rows, at item 4 (value -3) the deque holds positions 2,
3, 4 (values 3, -1, -3, decreasing); at item 5 (value 5) all three are
popped from the back, since none can be the largest of a window again.

## Laws

Checked in `../tests/laws.xtl` (10 checks), on 24 seeded random
vectors of lengths 2 to 25 with items -5 to 5, and every window length
k:

- the three moving sums equal each window's sum from Lists `w_indows`;
  the means equal Lists `m_ovingMean`;
- the deque maxima equal `n_wise`'s and the largest of each Lists
  window; the minima likewise; the deque makes n pushes and at most n
  pops for every k;
- Kadane's sum equals the scan form and the best sum of every window
  of every length, and its positions hold a run with that sum;
- on the sorted vector, for targets -10 to 10, the pointers find a pair
  exactly when the table does, and a found pair is two positions in
  order summing to the target;
- the two palindrome tests agree on random words over "ab" and accept
  every word followed by its reverse;
- both partitions around 0 split at the count of negative items, keep
  the items, put only negatives first; the mask form keeps order;
- for the items made 0 or more and bounds 0 to 12, the sliding
  window's length equals the table's, and its run's sum is within the
  bound;
- three-sum by pointers equals the n^3 table for targets -3 to 3.

Three refusals are pinned: a window longer than the items, the maximum
subarray of no items, a variable window over a negative item.

## Limits

- Writes and appends copy (`docs/audit.md` A3, ask X1): the textbook
  forms' counts (n pushes, n pops, n - 1 steps) are their cost in the
  textbook, not their time here. Deque's push copies its side as well
  (X_eTaL-data-structures' DS3, the same ask).
- Every loop is a self-call per item (audit A2, ask X2): fine to tens
  of thousands of items.
- The table forms use n^2 (three-sum n^3) memory: they are the array
  view of the same question, for teaching sizes.

## Demos

- [`demos/windows.xtl`](../demos/windows.xtl): a fortnight of
  temperatures: three-day totals and means, the warmest of each three
  days with the deque's rows, the best stretch of rises, two readings
  summing to a target, the cold days moved to the front, the longest
  stretch within a heating budget, three readings summing to 50.

## Provenance

Written for X_eTaL-algorithms. The techniques are standard ones of any
algorithms text; the code, examples and explanations here are original.
