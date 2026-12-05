### Saga 2: dynamic programming and strings (`algorithms-dp-strings`)

The research's first-five list's edit distance and the classic tables:
each table a value (a matrix, one row per prefix), its traceback a
value, the page replaying the table filling in as a heat map grid.
Recursion with memo beside the bottom-up table beside the array form
(a row computed from the previous one by a scan), as Saga 1 paired
loops and arrays.

1. **pins.** Move X_eTaL (to the newest pushed commit, {xs} or later),
   X_eTaL-libraries ({ls} or later) and X_eTaL-data-structures ({ds} or
   later) in their own commits, working through X_eTaL's breaking
   changes since bcdd353 (its `docs/X_eTaL-algorithms-asks.md`: globals
   assigned in functions, M6, with `xetal lint --fix`); every baseline
   and page re-run. Then X1's workaround goes: the library pages' and
   audit A3's "a write copies" text rewritten from new timings
   (`scripts/audit-timing.sh`), the probes re-pinned.
2. **edit-distance.** Library `Alignment`: edit distance (Levenshtein)
   by plain recursion (its call count, why a table), memoized, the
   bottom-up table and row by row; the traceback as a list of
   operations; LCS by the same table shape with its traceback;
   weighted costs as a tuple. Page: two words, the table filling in,
   the path back.
3. **subsequences.** Library `Subsequence`: the longest increasing
   subsequence by the O(n^2) table and by patience piles with
   bisection (Bisect's `l_ower`, from Saga 1), the subsequence itself
   recovered; maximum-sum and counting variants. Page: the piles.
4. **knapsack.** Library `Knapsack`: 0/1 and unbounded knapsack, coin
   change (fewest coins and number of ways), subset sum; each by its
   table and by a row updated in place (now cheap, X1), the chosen
   items recovered. Page: the capacity table.
5. **string-search.** Library `TextSearch`: naive search, KMP (its
   failure function as a value), the Z function, Rabin-Karp (rolling
   hash, its false matches counted), Boyer-Moore-Horspool (the shift
   table); every match position checked against X_eTaL-libraries'
   Strings as the oracle. Page: a pattern sliding along a text with
   each algorithm's comparisons counted.
6. **release.** README, plan review, Saga 3's steps, archive.

Every library step ends with the gate passing, its library page and
demo, CHANGES.md, this plan and the asks files updated, a commit and
a push.

