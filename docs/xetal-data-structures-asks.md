# Asks for X_eTaL-data-structures

What X_eTaL-algorithms needs from
[X_eTaL-data-structures](https://github.com/softwarewrighter/X_eTaL-data-structures),
the sibling repository of reusable data-structure libraries. The
dependency points one way: this repository may import its libraries
(through a pinned commit, as it imports X_eTaL-libraries); it never
depends on this one. This repository does not write those libraries:
each need is filed here, the algorithm waits or uses a local stand-in
named as a workaround on its library page, and the stand-in is removed
when the data structure lands in the pinned commit.

At the time of writing X_eTaL-data-structures holds only its first
commit and the research (`docs/research.pdf`, the same conversation
this repository's plan comes from), so every entry is open.

Each entry: status (open, filed, landed, dropped), what, which of
this repository's libraries or sagas need it, why, and the workaround
in use.

| # | Status | Ask | Needed by | Workaround |
| - | ------ | --- | --------- | ---------- |
| DS0 | open | Publish libraries in the layout of X_eTaL-libraries and X_eTaL-FBP (`libs/<Name>/src/<Name>.xtl`, tests and a reference page each), pushed, so this repository can pin a commit (`DATA_STRUCTURES_COMMIT`), clone it into `work/` and put its `libs/*/src` on `XETAL_PATH` | every later item | none needed yet |
| DS1 | open | Queue (FIFO and deque) and a binary heap / priority queue as values: `empty`, `push`, `pop` returning the new structure and the item, `peek`, `size`, `empty?`, with an invariant check (research 3.4, 10.1). Concrete Int and Float variants are enough (no generics, research A9) | Saga 3 (queue BFS, Dijkstra, Prim, Huffman, greedy scheduling); `Sorting` heapsort (Saga 1 step 8) could reuse the heap | heapsort keeps its own indexed heap vector inside `Sorting` (a sort that owns its heap is a fair textbook form); Saga 3 waits or writes stand-ins |
| DS2 | open | Graph representations with conversions between them: edge list, adjacency list (CSR offsets and targets), adjacency matrix; and union-find (parent vector with rank and path compression) | Saga 3 (BFS both ways, DFS, topological sort, shortest paths, Kruskal) | X_eTaL-libraries' Graphs for the matrix form; the rest waits |
| DS3 | open | The shared explorer infrastructure the research puts in X_eTaL-data-structures first (section 9.3): the trace shape (states, counters, source spans) and the Rust/Yew visualizer components (bar chart, array cells, grid, node-link), consumed here through the pin | Saga 5 (the explorer site); the traced variants of Saga 1 already return states and counts as plain values (plan A4) so they can be fitted to the shape | traces are plain tuples of a states matrix and counters until the shape is agreed |
