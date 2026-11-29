# Bisect

Searching, written out. X_eTaL finds an item with one built-in
(`v i_ndexOf x`); this library shows the searches themselves and what
each costs: linear search (the textbook loop beside a mask), binary
search with every probe it makes, the bounds that say where an item
goes, the array way of finding a bound with no bisection at all, and
two searches that beat binary search on the right inputs.

```
"bi:" u_se< "Bisect"
```

Put each library's `src/` directory on `XETAL_PATH` (`scripts/xt`
does; see the [README](../../../README.md)); `bi:` is the recommended
alias. Live: [the Bisect page](https://softwarewrighter.github.io/X_eTaL-algorithms/bisect/).

Positions are 1-origin and 0 means not found. Every search but the
linear ones takes a vector sorted ascending.

## Functions

### Linear search

| Function | Type | What |
| -------- | ---- | ---- |
| `v bi:l_inear x` | `Eq a => a -> a -> Int` | the first position of x by the textbook loop, one comparison per item until a match; 0 if absent |
| `v bi:l_inearMask x` | `Eq a => a -> a -> Int` | the same as an array: every item compared at once, the first 1 of the mask kept |
| `v bi:l_inearCount x` | `Eq a => a -> a -> Int` | the comparisons the loop makes: the match's position, or n |

### Binary search

| Function | Type | What |
| -------- | ---- | ---- |
| `v bi:b_inary x` | `Ord a => a -> a -> Int` | a position of x (any of equal items) by halving the range lo to hi; 0 if absent |
| `v bi:b_inaryRec x` | `Ord a => a -> a -> Int` | the same by recursion on halves of the vector itself, the answer offset back |
| `v bi:b_inaryTrace x` | `Ord a => a -> a -> (Int, Int, Int)` | traced: (position or 0, one row (lo, hi, mid) per probe, (probes)) |

### Bounds

| Function | Type | What |
| -------- | ---- | ---- |
| `v bi:l_ower x` | `Ord a => a -> a -> Int` | the first position whose item is at least x (n + 1 if none): where x goes before its equals, by bisection |
| `v bi:u_pper x` | `Ord a => a -> a -> Int` | the first position whose item is greater than x: where x goes after its equals |
| `v bi:l_owerArray x` | `Ord a => a -> a -> Int` | the lower bound as one count, `1 + '+ r_/ v < x`: n comparisons at once, no bisection |
| `v bi:l_owers xs` | `Ord a => a -> a -> Int` | the lower bound of every query at once: a table of comparisons, each row counted |
| `v bi:c_ount x` | `Ord a => a -> a -> Int` | how many items equal x: upper minus lower |
| `v bi:f_ind x` | `Ord a => a -> a -> Int` | the first position of x, 0 if absent: the lower bound, if its item is x |

### Exponential and interpolation search

| Function | Type | What |
| -------- | ---- | ---- |
| `v bi:e_xponential x` | `(Ord a, Num b) => a -> a -> (Int, b)` | the lower bound by galloping (probe 1, 2, 4, ... until an item is at least x) then bisecting the last gap: (position, probes) |
| `v bi:i_nterpolation x` | `Num a => Int -> Int -> (Int, a)` | a position of x in sorted Ints by guessing from the values at the range's ends: (position or 0, probes) |

## Examples

From `../tests/basics.xtl` (`v` is `10 20 20 30 40 50 60 70`):

```
      v bi:l_inear 30
4
      v bi:b_inary 35
0
      (p, probes, counts) := v bi:b_inaryTrace 70
      probes
1 8 4
5 8 6
7 8 7
8 8 8
      v bi:l_ower 20
2
      v bi:u_pper 20
4
      v bi:l_owers 5 20 35 70 99
1 2 5 8 9
      v bi:e_xponential 70
(8, 6)
      (10 * r_ange 100) bi:i_nterpolation 730
(73, 1)
```

## Laws

Checked in `../tests/laws.xtl` (7 checks) on seeded random inputs:
sorted vectors with repeats of every length from 1 to 40 and 40
queries from -9 to 110 (inside and outside the range):

- linear search: the loop, the mask and the built-in `i_ndexOf` agree;
- binary search (both forms) returns nonzero exactly for the members,
  always at an item equal to the query;
- the lower bound equals the whole-array count and the all-at-once
  form; the upper bound minus 1 equals X_eTaL-libraries' Lists
  `b_search`; `bi:f_ind` equals X_eTaL-libraries' Search `p_osition`;
  `bi:c_ount` equals the number of equal items;
- binary search never makes more than floor(log2 n) + 1 probes;
- exponential search lands on the lower bound;
- interpolation search finds exactly the members (on distinct values),
  in 1 probe on evenly spread values and in more than 100 on values
  crowded at one end.

## Costs

| Search | Probes (comparisons) | Needs |
| ------ | -------------------- | ----- |
| linear (`l_inear`) | up to n | nothing |
| mask (`l_inearMask`, `l_owerArray`) | n, all at once | nothing; one whole-array step |
| binary (`b_inary`, bounds) | at most floor(log2 n) + 1 | sorted |
| exponential | about 2 log2 p for an answer at p | sorted; wins when x is near the front |
| interpolation | about log2 log2 n on evenly spread values, up to n on skewed ones | sorted Ints |

Each search makes one stack frame per probe (recursion is the loop,
[`docs/audit.md`](../../../docs/audit.md) A1). `bi:b_inaryRec` takes
and drops halves of the vector; X_eTaL-data-structures measured
`d_rop` to give a view rather than a copy (n drops grow linearly; its
`docs/xetal-asks.md`, DS3), so the halving costs no copying there.

## Demos

- [`demos/search.xtl`](../demos/search.xtl): 7300 in a thousand
  multiples of 10, by linear search (730 comparisons), binary search
  (8 probes, traced), the bounds on a vector with repeats, exponential
  search near the front and far in, and interpolation search (1 probe).

## Provenance

Written for X_eTaL-algorithms. Binary search, exponential search
(Bentley and Yao, 1976) and interpolation search (Peterson, 1957) are
standard; the code and explanations here are original.
