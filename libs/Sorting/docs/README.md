# Sorting

The elementary sorts, written out as the textbook gives them, beside
the array form an array language suggests. Each sort is a loop by
guarded recursion that exchanges items with `a_mend`; each has a
traced variant that returns what it did as values (a state per step,
the comparisons and swaps it made) and a keyed variant that carries
items along with their keys, which shows the stable sorts apart from
the others. None calls the built-in `s_ort`: the tests compare with it.

```
"so:" u_se< "Sorting"
```

Put each library's `src/` directory on `XETAL_PATH` (`scripts/xt`
does; see the [README](../../../README.md)); `so:` is the recommended
alias. Live: [the Sorting page](https://softwarewrighter.github.io/X_eTaL-algorithms/sorting/).

Every sort is ascending and takes a vector of Ints, Floats or Chars.
A traced sort returns (sorted, states, counts): states one row per
step (the input first, then the vector after each bubble pass, each
selection, each item inserted), counts (comparisons, swaps), where a
swap exchanges two items. A keyed sort takes (keys, items), two vectors
of one length, and returns both in key order.

## Functions

### The sorts

| Function | Type | What |
| -------- | ---- | ---- |
| `so:b_ubble v` | `Ord a => a -> a` | bubble sort: passes of neighbor exchanges, each one shorter, until a pass exchanges nothing |
| `so:s_election v` | `Ord a => a -> a` | selection sort: the least item into place 1, the least of the rest into place 2, ... |
| `so:i_nsertion v` | `Ord a => a -> a` | insertion sort: each item in turn sinks into the sorted items before it |
| `so:s_hell v` | `Ord a => a -> a` | Shell sort: insertion among items a gap apart, for each gap of `so:g_aps n` |
| `so:g_aps n` | `Int -> Int` | Shell's gaps for n items: n/2, n/4, ..., 1, rounded down |
| `so:r_ankSort v` | `Ord a => a -> a` | the array form: every item written to its place at once |
| `so:r_anks v` | `Ord a => a -> Int` | each item's place: one more than the items less than it, plus the equal items before it (one table of comparisons) |

### Traced and keyed

| Function | Type | What |
| -------- | ---- | ---- |
| `so:b_ubbleTrace v` | `Ord a => a -> (a, a, Int)` | a state per pass |
| `so:s_electionTrace v` | `Ord a => a -> (a, a, Int)` | a state per place filled |
| `so:i_nsertionTrace v` | `Ord a => a -> (a, a, Int)` | a state per item inserted |
| `so:s_hellTrace v` | `Ord a => a -> (a, a, Int)` | a state per item sunk, gap after gap |
| `so:b_ubbleBy (keys, items)` | `Ord a => (a, b) -> (a, b)` | keyed bubble sort: stable |
| `so:s_electionBy (keys, items)` | `Ord a => (a, b) -> (a, b)` | keyed selection sort: not stable |
| `so:i_nsertionBy (keys, items)` | `Ord a => (a, b) -> (a, b)` | keyed insertion sort: stable |
| `so:s_hellBy (keys, items)` | `Ord a => (a, b) -> (a, b)` | keyed Shell sort: not stable |

(The pinned types of the traced forms are a little more general than
shown, `Num b` for the counts of insertion and Shell sort; they are
Ints.)

### Properties

| Function | Type | What |
| -------- | ---- | ---- |
| `so:s_orted? v` | `Ord a => a -> Int` | 1 if every neighbor pair is in order (fewer than two items are) |
| `a so:p_ermutation? b` | `Eq a => a -> a -> Int` | 1 if b has the items of a, each as many times |
| `so:i_nversions v` | `Ord a => a -> Int` | the pairs out of order: the swaps bubble and insertion sort make |

## Counts

| Sort | Comparisons, sorted input | Comparisons, reversed | Swaps |
| ---- | ------------------------- | --------------------- | ----- |
| bubble | n - 1 | n(n-1)/2 | one per inversion |
| selection | n(n-1)/2 | n(n-1)/2 | at most n - 1 (n/2 on reversed input, rounded down) |
| insertion | n - 1 | n(n-1)/2 | one per inversion |
| Shell | the sum of n - g over the gaps | 22 for 8 items (insertion: 28) | at most one per inversion |

Each formula is a test (below). For 8 items reversed (28 inversions),
bubble and insertion sort make 28 comparisons and 28 swaps, selection
sort 28 comparisons and 4 swaps, Shell sort 22 comparisons and 12
swaps.

## Examples

From `../tests/basics.xtl`:

```
      so:i_nsertion "sorting"
ginorst
      so:r_anks 5 2 4 6 1 3
5 2 4 6 1 3
      so:i_nversions 5 2 4 6 1 3
9
      (bw, brows, bcounts) := so:b_ubbleTrace 5 4 3 2 1
      brows
5 4 3 2 1
4 3 2 1 5
3 2 1 4 5
2 1 3 4 5
1 2 3 4 5
      bcounts
10 10
      so:i_nsertionBy (2 2 1, "abc")
(1 2 2, cab)
      so:s_electionBy (2 2 1, "abc")
(1 2 2, cba)
```

The keyed forms show stability: the keys 2 2 carry a and b; insertion
sort keeps a before b, selection sort swaps a past b to bring the 1 to
the front.

## Laws

Checked in `../tests/laws.xtl` (9 checks), on 31 seeded random
vectors of lengths 0 to 30 with items 1 to 10 (so with repeats):

- every sort, the rank sort included, equals the built-in `s_ort`;
- Shell sort's output is ordered (`so:s_orted?`) and a permutation of
  its input (`so:p_ermutation?`);
- on reversed input of 1 to 12 items, and on sorted input, the counts
  are the formulas of the table above, exactly;
- bubble and insertion sort make one swap per inversion, Shell sort at
  most that many;
- `so:r_anks v` is `g_rade g_rade v`;
- keyed bubble and insertion sort carry the items in the order of the
  built-in `g_rade` (which is stable); keyed selection and Shell sort
  are shown to reorder equal keys;
- insertion sort's states are one per item, from the input to the
  result.

## Limits

- A write copies the vector (`a_mend`, see
  [`docs/audit.md`](../../../docs/audit.md) A3, ask X1): each swap costs
  time proportional to n here, so the time of a textbook sort is not
  its textbook complexity. The counts are.
- Each step of a loop is a self-call (audit A2, ask X2); the deepest
  loop is a pass or a sinking item, at most n frames.
- A traced sort keeps every state: n rows of n items. Fine for
  teaching sizes, not for large inputs.
- `so:s_orted?` compares the vector without its last item against the
  vector without its first: `2 '<= n_wise v` would be the array idiom,
  but `n_wise` takes a function `a -> a -> a` and so refuses a
  comparison of Floats or Chars (ask X4, audit A12).

## Demos

- [`demos/bars.xtl`](../demos/bars.xtl): each sort's states drawn as
  bars side by side, the counts on reversed input, and sorting cards by
  number with their suits carried along.

## Provenance

Written for X_eTaL-algorithms; the sorts are the standard ones of any
algorithms text, the code and explanations here are original.
