# Sorting

Sorting algorithms, written out as the textbook gives them, beside the
array forms an array language suggests: the elementary sorts (bubble,
selection, insertion, Shell), merge sort, quicksort, heapsort, the
sorts that compare nothing (counting, radix, bucket), and selection of
the k-th item and the k largest. Each sort is a loop by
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

Every sort is ascending and takes a vector of Ints, Floats or Chars,
except counting and radix sort (Ints) and bucket sort (Floats from 0 up
to but not including 1).
A traced sort returns (sorted, states, counts): states one row per
step (the input first, then the vector after each bubble pass, each
selection, each item inserted, each merge, each partition, each digit),
counts (comparisons, swaps), where a swap exchanges two items, or, for
merge sort and radix sort, (comparisons, moves), a move being one item
written. A keyed sort takes (keys, items), two vectors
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
| `so:s_orted? v` | `Ord a => a -> Int` | 1 if every neighbor pair is in order (fewer than two items are): v without its last item compared with v without its first, `(-1 d_rop v) <= 1 d_rop v` |
| `a so:p_ermutation? b` | `Eq a => a -> a -> Int` | 1 if b has the items of a, each as many times |
| `so:i_nversions v` | `Ord a => a -> Int` | the pairs out of order: the swaps bubble and insertion sort make |

### Merge sort

| Function | Type | What |
| -------- | ---- | ---- |
| `a so:m_erge b` | `Ord a => a -> a -> a` | two ascending vectors merged, taking the smaller front item each time (a's on a tie) |
| `so:m_ergeSort v` | `Ord a => a -> a` | merge sort, functionally: sort each half, merge; stable |
| `so:m_ergeSortBy (keys, items)` | `Ord a => (a, b) -> (a, b)` | keyed merge sort: stable |
| `so:m_ergeCount v` | `Ord a => a -> Int` | the comparisons the functional merge sort makes |
| `so:m_ergeSortTrace v` | `Ord a => a -> (a, a, Int)` | top-down merge sort on index ranges, written back by `a_mend`: a state per merge, (comparisons, moves) |
| `so:m_ergeUp v` | `Ord a => a -> a` | bottom-up merge sort: runs of 1, 2, 4, ... merged in passes, no recursion on halves |
| `so:m_ergeUpTrace v` | `Ord a => a -> (a, a, Int)` | traced: a state per pass, (comparisons, moves) |

### Quicksort and selection

| Function | Type | What |
| -------- | ---- | ---- |
| `so:q_uick v` | `Ord a => a -> a` | quicksort as an array program: the first item is the pivot; masks pick the items less than, equal to and greater than it, and the outer parts are sorted the same way. Stable, since masks keep order |
| `so:q_uickLomuto v` | `Ord a => a -> a` | quicksort in place: Lomuto's partition around the last item, then each side; not stable |
| `so:q_uickLomutoTrace v` | `Ord a => a -> (a, a, Int)` | traced: a state per partition, (comparisons, swaps) |
| `t so:q_uickSelect v` | `Ord a => Int -> a -> a` | the t-th smallest item (1 the least) by quickselect: partition, keep only the side holding place t |
| `t so:q_uickSelectTrace v` | `Ord a => Int -> a -> (a, a, Int)` | traced: (the item, a state per partition, (comparisons, swaps)) |
| `t so:t_opK v` | `Ord a => Int -> a -> a` | the t largest items, largest first: quickselect, then only those t sorted |

A place outside 1 to n is refused, `error[range]`.

### Heapsort

| Function | Type | What |
| -------- | ---- | ---- |
| `so:h_eapify v` | `Ord a => a -> a` | v arranged as a max-heap in place (item i at least items 2i and 2i + 1), built from the last parent up |
| `so:h_eap? v` | `Ord a => a -> Int` | 1 if every item is at most its parent (item j's parent is item j div 2) |
| `so:h_eapSort v` | `Ord a => a -> a` | heapsort in its own heap vector: heapify, then repeatedly exchange the largest to the end and sift down; not stable |
| `so:h_eapSortTrace v` | `Ord a => a -> (a, a, Int)` | traced: the input, the heap, then a state per extraction, (comparisons, swaps) |

The heap belongs to the sort, as in the textbook; the priority queue
other algorithms need is X_eTaL-data-structures' (its DS2).

### Counting, radix and bucket sort

| Function | Type | What |
| -------- | ---- | ---- |
| `so:c_ounting v` | `Int -> Int` | counting sort: count each value from the least to the greatest, a running total of the counts gives each value's first place, every item placed in input order. No comparison; n + m steps for m possible values |
| `so:c_ountingBy (keys, items)` | `(Int, a) -> (Int, a)` | keyed counting sort: stable |
| `so:r_adix v` | `Int -> Int` | radix sort (Ints of 0 or more; `error[negative]` otherwise): a stable counting pass by the ones digit, then the tens, ..., one pass per digit of the largest |
| `so:r_adixTrace v` | `Int -> (Int, Int, Int)` | traced: a state per digit, (0 comparisons, moves) |
| `so:b_ucket v` | `Float -> Float` | bucket sort (Floats from 0 up to but not including 1; `error[range]` otherwise): n buckets by value, then one insertion pass, which only moves items within their bucket |
| `so:b_ucketTrace v` | `Float -> (Float, Float, Int)` | traced: the input, the items by bucket, then the insertion pass's states and counts |

(Pinned types: some counts are inferred as `Num b`; they are Ints.)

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

| Sort | Comparisons | Second count |
| ---- | ----------- | ------------ |
| merge (any form) | (n/2) log2 n on sorted or reversed 2^k items; at most about n log2 n | n log2 n moves for 2^k items |
| quicksort (Lomuto) | n(n-1)/2 on sorted distinct items (no swaps); on average 2(n+1)H(n) - 4n on random distinct items, about 1.39 n log2 n | swaps |
| quickselect | a few times n on average; fewer than the Lomuto sort of the same items (tested, 100 items) | swaps |
| heapsort | O(n log n) on any input: within 2n floor(log2 n) on every input tested | swaps |
| counting, radix | none | radix: n moves per digit of the largest item |
| bucket | the insertion pass's: one swap per inversion left within a bucket | swaps |

### Every sort side by side

From `../demos/compare.xtl`: 64 seeded random Ints from 1 to 1000 (one
value repeated), the same sorted, and reversed. Each sort's counts,
(comparisons, swaps or moves); every result equals the built-in
`s_ort`, and keyed by the last digit, merge, insertion and counting sort
order the items as the built-in `g_rade` does (stable), selection and
Shell sort do not.

| Sort | Random | Sorted | Reversed |
| ---- | ------ | ------ | -------- |
| bubble | 1950, 1020 | 63, 0 | 2016, 2015 |
| selection | 2016, 62 | 2016, 0 | 2016, 33 |
| insertion | 1079, 1020 | 63, 0 | 2016, 2015 |
| Shell | 483, 194 | 321, 0 | 449, 191 |
| merge, top-down (moves) | 304, 384 | 192, 384 | 192, 384 |
| merge, bottom-up (moves) | 304, 384 | 192, 384 | 192, 384 |
| quicksort, Lomuto | 346, 153 | 2010, 1 | 2016, 32 |
| heapsort | 578, 331 | 593, 362 | 525, 288 |
| radix (moves) | 0, 192 | 0, 192 | 0, 192 |

Reversed input has 2015 inversions here (one pair is equal), so
bubble and insertion sort make 2015 swaps. Lomuto on the sorted items
makes 2010 comparisons, not n(n-1)/2 = 2016, and one swap, because of
the repeat: an item equal to the pivot is not moved left. Counts are
the textbook cost; time here is not (see Limits).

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

From `../tests/advanced.xtl`:

```
      1 3 5 so:m_erge 2 3 4 6
1 2 3 3 4 5 6
      3 so:q_uickSelect 5 2 4 6 1 3 2
2
      3 so:t_opK 5 2 4 6 1 3 2
6 5 4
      so:h_eapify 5 2 4 6 1 3 2
6 5 4 2 1 3 2
      so:c_ountingBy (2 1 2 1, "abcd")
(1 1 2 2, bdac)
      (rs, rsRows, rsCounts) := so:r_adixTrace 170 45 75 90 802 24 2 66
      rsRows
170 45  75 90 802  24   2  66
170 90 802  2  24  45  75  66
802  2  24 45  66 170  75  90
  2 24  45 66  75  90 170 802
      rsCounts
0 24
```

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

And in `../tests/laws-advanced.xtl` (11 checks), on the same kind of
vectors:

- merge sort (functional, top-down on ranges, bottom-up), both
  quicksorts, heapsort, counting sort (on v - 5, so with negatives) and
  radix sort (on 37 v) equal the built-in `s_ort`; merging the sorted
  halves of v gives `s_ort v`;
- on 2^k items, sorted or reversed (k from 0 to 6), every merge sort
  makes (n/2) k comparisons and n k moves, bottom-up in k passes;
- Lomuto quicksort on 1 to 12 sorted items makes n(n-1)/2 comparisons
  and no swap;
- `so:h_eapify` gives a heap (`so:h_eap?`) with the same items;
  heapsort's comparisons are within 2n floor(log2 n);
- quickselect equals X_eTaL-libraries' Search `k_th`, and top-k its
  `t_op`, for every k; on 100 random items quickselect of the median
  makes fewer comparisons than sorting them;
- keyed merge and counting sort carry the items in `g_rade`'s order;
- radix sort of random items from 1 to 1000 makes one pass per digit
  of the largest and n moves per pass, no comparison;
- bucket sort sorts random Floats; its swaps are the inversions left
  within buckets, never more than the input's.

Three refusals are pinned: radix sort of a negative Int, bucket sort
of 1.0, quickselect of place 4 of 3 items.

## Limits

- A write copies the vector (`a_mend`, see
  [`docs/audit.md`](../../../docs/audit.md) A3, ask X1): each swap costs
  time proportional to n here, so the time of a textbook sort is not
  its textbook complexity. The counts are.
- Each step of a loop is a self-call (audit A2, ask X2); the deepest
  loop is a pass or a sinking item, at most n frames. Lomuto quicksort
  on sorted input recurses n deep, a merge n deep: fine to tens of
  thousands of items, not to millions.
- Merging appends with `c_at`, which copies as `a_mend` does (ask X1).
- A traced sort keeps every state: n rows of n items. Fine for
  teaching sizes, not for large inputs.
- `so:s_orted?` checks a vector. Whether the rows of a matrix are in
  order needs a comparison of whole rows, not item by item; it is not
  here yet.

## Demos

- [`demos/bars.xtl`](../demos/bars.xtl): each elementary sort's states
  drawn as bars side by side, the counts on reversed input, and sorting
  cards by number with their suits carried along.
- [`demos/advanced.xtl`](../demos/advanced.xtl): merge sort (bottom-up
  and top-down), Lomuto quicksort, heapsort and quickselect drawn the
  same way; radix sort digit by digit.
- [`demos/compare.xtl`](../demos/compare.xtl): every traced sort's
  counts on random, sorted and reversed input, the table above.

## Provenance

Written for X_eTaL-algorithms; the sorts are the standard ones of any
algorithms text, the code and explanations here are original.
