# Processes

Factorial and Fibonacci as computational processes, after section 1.2
of *Structure and Interpretation of Computer Programs*: a procedure is
one thing, the process it generates another. Every function here
computes the same numbers; what differs is the shape of the
computation: how much is left waiting, what state is carried, how
often the same work is repeated. Where the shape is the lesson, it is
returned as data.

```
"pc:" u_se< "Processes"
```

Put each library's `src/` directory on `XETAL_PATH` (`scripts/xt`
does; see the [README](../../../README.md)); `pc:` is the recommended
alias.

## Functions

### Factorial

| Function | Type | Process |
| -------- | ---- | ------- |
| `pc:f_actRec n` | `Num a => a -> a` | linear recursive: `n * f(n - 1)`, each multiplication deferred until the call below returns |
| `pc:f_actIter n` | `Num a => a -> a` | iterative: the state (counter, product) carried by a self-call in tail position |
| `pc:f_actPower n` | `Int -> Int` | the iterative step applied n times by `p_ower` |
| `pc:f_actArray n` | `Int -> Int` | array: `'* r_/ r_ange n`, the product of 1 to n |
| `pc:f_acts n` | `Int -> Int` | array: `'* s_\ r_ange n`, the factorials of 1 to n |

### Fibonacci, F(0) = 0, F(1) = 1

| Function | Type | Process |
| -------- | ---- | ------- |
| `pc:f_ibTree n` | `Num a => a -> a` | tree recursion: `F(n - 1) + F(n - 2)`, the same subproblems solved again and again |
| `pc:f_ibIter n` | `(Num a, Num b) => a -> b` | iterative: the pair (F(k), F(k + 1)) carried n steps |
| `pc:f_ibPower n` | `Num a => Int -> a` | the pair step applied n times by `p_ower` |
| `pc:f_ibs n` | `Num a => Int -> a` | array: F(0) to F(n), each new item the sum of the last two |
| `pc:f_ibMatrix n` | `Num a => Int -> a` | linear algebra: the nth power of `1 1 / 1 0` by `i_nner`, F(n) in row 1, column 2 |
| `pc:f_ibDoubling n` | `Num a => Int -> a` | fast doubling: F(2k) and F(2k + 1) from F(k) and F(k + 1) |

### The processes as data

| Function | Type | What |
| -------- | ---- | ---- |
| `pc:f_actExpansion n` | `Int -> Box Char` | the linear recursive process for n (at least 1) as SICP draws it: 2n lines, the expansion then the contraction, each a boxed string (`m_ix` lays them out) |
| `pc:f_actDeferred lines` | `Box Char -> Int` | the deferred multiplications on each line of an expansion, counted from the lines themselves: 0 up to n - 1 and back to 0 |
| `pc:f_actTable n` | `Int -> Int` | the iterative process as its state table, one row (counter, product) per step, (n, 1) to (0, n!) |
| `pc:f_ibTreeTrace n` | `Num a => Int -> (Int, a, Int)` | the tree recursion instrumented: (F(n), the number of calls, how often each F(k) was computed for k = 0 to n) |

## Examples

From `../tests/basics.xtl`:

```
      m_ix pc:f_actExpansion 5
f 5
5 * f 4
5 * 4 * f 3
5 * 4 * 3 * f 2
5 * 4 * 3 * 2 * f 1
5 * 4 * 3 * 2 * 1
5 * 4 * 3 * 2
5 * 4 * 6
5 * 24
120
      pc:f_actDeferred pc:f_actExpansion 5
0 1 2 3 4 4 3 2 1 0
      pc:f_actTable 5
5   1
4   5
3  20
2  60
1 120
0 120
      (f, calls, times) := pc:f_ibTreeTrace 6
      calls
25
      times
5 8 5 3 2 1 1
```

The recursive process grows and shrinks (the deferred column); the
iterative one keeps two numbers. Tree recursion for F(6) makes 25
calls and computes F(1) eight times.

## Laws

Checked in `../tests/laws.xtl` (16 checks):

- every factorial form agrees for n from 0 to 20, and with
  X_eTaL-libraries' Combinatorics `f_actorial`; `pc:f_acts 20` is the
  same 20 numbers; `pc:f_actRec 25.0` is near the Float product;
- every fast Fibonacci form agrees from 0 to 90, on 30 seeded random n
  too, tree recursion to 20, and F(1) to F(90) agree with
  X_eTaL-libraries' Numbers `f_ib 90`;
- tree recursion for F(n) makes 2 F(n + 1) - 1 calls and computes F(k)
  F(n - k + 1) times (k from 1);
- the expansion has 2n lines, its deferred count rises to n - 1 and
  falls, and it ends with n!; the state table has n + 1 rows and ends
  at (0, n!).

## Costs and limits

| Function | Steps | Space (at the pinned X_eTaL) |
| -------- | ----- | ----- |
| `f_actRec`, `f_actIter` | n | n stack frames, both |
| `f_actPower`, `f_ibPower`, `f_ibs` | n | constant stack (`f_ibs` keeps n + 1 numbers) |
| `f_actArray`, `f_acts` | n | the array of 1 to n |
| `f_ibTree` | 2 F(n + 1) - 1 calls (exponential) | n stack frames |
| `f_ibIter` | n | n stack frames |
| `f_ibMatrix` | n matrix products | constant |
| `f_ibDoubling` | about log2 n | about log2 n frames |

- **An iterative process here still grows the stack.** SICP's
  iterative process runs in constant space because Scheme runs tail
  calls in constant space; X_eTaL (at the pinned commit) does not, so
  `f_actIter` and `f_ibIter` carry a constant state but use a frame
  per step, and stop near a million steps (`error[stack-overflow]`).
  The `p_ower` forms are the constant-space iterative processes. See
  ask X2 in [`docs/xetal-asks.md`](../../../docs/xetal-asks.md) and
  [`docs/audit.md`](../../../docs/audit.md) A1, A2.
- **Ints stop at 20! and F(92)** (F(91) for `f_ibDoubling`, which also
  computes F(n + 1)): past them X_eTaL refuses with
  `error[integer-overflow]` (`../tests/overflow.xtl`) rather than
  wrapping. The recursive and iterative forms accept a Float for an
  approximation (`pc:f_actRec 25.0`).
- `f_ibMatrix` raises the matrix by n products, not by squaring; fast
  doubling is the logarithmic form.

## Demos

- [`demos/processes.xtl`](../demos/processes.xtl): the factorial of 6
  by the recursive process (expansion and deferred work), the
  iterative process (state table) and as an array; F(12) by tree
  recursion with its 465 calls, then by the processes that do not
  repeat work.

## Provenance

Written for X_eTaL-algorithms. The processes and their names follow
SICP section 1.2 (explanations and code here are original); the
Fibonacci matrix and fast doubling identities are standard.
