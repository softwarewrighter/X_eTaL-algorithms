# Capability audit

What the known-good X_eTaL (`XETAL_COMMIT`; found at bee71d5, every
probe re-run unchanged at bcdd353 and 7d726a4) and
X_eTaL-libraries (`LIBRARIES_COMMIT` c7e812e, re-run unchanged at 98e174e) can do for the
algorithms in `docs/plan.md`, found by running small programs. Each
finding has a probe in `audit/`, pinned by reg-rs
(`scripts/test-audit.sh`, `just test-audit`, in the gate): when a pin
moves, a changed baseline is a changed capability, and this page and
`docs/xetal-asks.md` change with it. Timings are not pinned (they vary
by machine); `scripts/audit-timing.sh` (`just audit-timing`) reproduces
them. Measured on an Apple-silicon Mac, release build.

## Summary

| # | Finding | Probe | Consequence |
| - | ------- | ----- | ----------- |
| A1 | Recursion is the loop and goes about a million frames deep | `a1-recursion.xtl` | textbook loops by guarded recursion are fine at teaching and test sizes |
| A2 | A self-call in tail position is not run in constant stack | `a2-tail-overflow.xtl` | an "iterative" process is iterative in its state, not its space; ask X2 |
| A3 | `a_mend` copies the whole array on every write, even on a `!` variable | `a3-amend.xtl`, timings below | a textbook in-place sort costs O(n) per write here; ask X1 |
| A4 | `p_ower` over a tuple state is a counted loop | `a4-power-state.xtl` | the iterative processes of SICP 1.2 are one line each |
| A5 | A library function takes function arguments, with inferred types | `a5-function-args.xtl`, `lib/Probe.xtl` | FixedPoint and the skeletons can be plain functions (plan Q2 answered) |
| A6 | A trace is a value: states as matrix rows, counts beside them | `a6-trace.xtl` | the traced variants of plan A4 work as designed |
| A7 | `r_oll!` repeats under `--seed`; Check reports properties | `a7-seeded-properties.xtl` | property tests on random inputs are repeatable baselines |
| A8 | Numbers, Combinatorics, Search, Lists answer as oracles | `a8-libraries.xtl` | differential tests inside X_eTaL |
| A9 | A `.xtlm` macro reads its argument's source text | `a9-macro.xtlm`, `a9-macro-use.xtl` | labeling a computation with its source is a macro's job |
| A10 | `[]TS` gives the time to the millisecond | `a10-timing.xtl` | rough timings in a program; real ones outside |
| A11 | A tuple pattern rebinds an immutable name without an error (a bug) | `a11-pattern-rebind.xtl` | distinct names in every pattern; ask X3 |
| A12 | `n_wise` folds each window, so a window of a comparison type checks only on Ints | `a12-nwise-compare.xtl` | order is checked by comparing two `d_rop`s; ask X4 dropped (by design) |

## A1. Recursion depth

There is no while loop: a loop is a function that calls itself under a
guard (`n = 0 ? acc; ...`). A self-call with an accumulator runs a
million deep; a linear recursive process (`n + u:s_um n - 1`, the
addition still to do) runs half a million deep. `scripts/audit-timing.sh`
narrows both limits to between 0.5 and 2 million frames (tail: 1
million ok, 2 million overflows; non-tail: half a million ok, 1
million overflows). The error is `error[stack-overflow]: recursion is
too deep`, located at the guard.

A plain counted loop by recursion costs about 2.5 microseconds per
step (128,000 steps in 0.32 s).

## A2. Tail calls use stack

The tail-position loop of A1 overflows at two million calls, where a
constant-stack loop would not. So the iterative processes of SICP 1.2
(factorial with an accumulator, Fibonacci by a state pair) are
iterative in the state they carry but still grow the stack; the
Processes library says so and does not claim constant space (plan
A7). `p_ower` (A4) is the bounded-space way to run a counted iterative
process. Ask X2.

## A3. The cost of a write

`v a_mend (i, x)` is a new array with item i replaced, the original
unchanged; it works in a recursive loop (a bubble pass) and on a `!`
variable. Every write copies the array, so n writes into an n-item
array cost O(n^2), against O(n) for the same loop without the writes:

| n | n writes by `a_mend` | the same loop, no writes |
| - | -------------------- | ------------------------ |
| 2,000 | 0.04 s | 0.01 s |
| 8,000 | 0.54 s | 0.02 s |
| 32,000 | 7.9 s | 0.08 s |
| 128,000 | 128 s | 0.32 s |

(user time; quadrupling n multiplies the writes' time by about 15.)
A `!` variable (`w! := w! a_mend (i, 7)` in a loop) measured the same:
0.37 s at 8,000 and 5.9 s at 32,000.

Consequences: a textbook sort here (bubble, insertion, Lomuto
partition) does O(n) work per swap that the textbook does in O(1), so
its time is not its textbook complexity. The libraries report counts
(comparisons, swaps, writes), which are the textbook complexity, and
state the copying cost on the page; timing comparisons between the
textbook and array forms (plan A3) must say that the textbook form
pays it. Ask X1 (an in-place update when the array has one owner).

## A4. Counted loops by p_ower

`n 'f p_ower state` applies a step to a tuple state n times: ten
Fibonacci steps from `(0, 1)` give F(10) = 55; five factorial steps
from `(5, 1)` give `(0, 120)`. A loop that stops on a condition is
guarded recursion (A1), as Euclid's algorithm is.

## A5. Functions as arguments across a library boundary

A library function names a function parameter with an underline
(`{ f_ g -> ... f_ g ... }`) and the caller passes a quoted function:
a built-in (`'c_os`), a user function (`'u:a_vg`) or a lambda (`'{ _r *
2 }`). `'c_os pr:f_ix 1.0` finds cosine's fixed point
(0.7390851332451103); `'u:a_vg pr:f_ix 1.0`, Newton's step for the
square root of 2, gives 1.414213562373095. The probe library is
imported by a relative path (`"pr:" u_se< "lib/Probe.xtl"`). Inferred
types (pinned in `types-Probe`): `l:f_ix : (Float -> Float) -> Float ->
Float` (monomorphic, from its Float tolerance), `l:t_wice : Any a => (a
-> a) -> a -> a`. Plan Q2 is answered: yes, cleanly.

## A6. Traces as values

A bubble sort that threads `(v, i, frames, comparisons, swaps)` through
its recursion returns `(sorted, frames, counts)`: for `4 3 2 1`, 13
frames (the start and one per comparison), 9 comparisons and 6 swaps,
n(n-1)/2 as the textbook says. Frames are rows of one matrix
(`frames c_at (1 c_at t_ally w) r_eshape w`); rows of different
lengths (the levels of a recursion) are boxes, laid out by `m_ix` with
0 padding. No printing and no `!` variable are needed. Two syntax
points met on the way: a guard (`c ? x`) is a statement of a lambda,
not an expression inside one (a conditional value is a helper
function), and a computed value next to a literal is not a strand (`1
(t_ally w)` is `error[adjacent-values]`; write `1 c_at t_ally w`).

## A7. Seeded random inputs and property checks

`r_oll!` under `--seed 1` (which `scripts/xt run` always passes)
gives the same numbers on every run, so a property test over random
inputs is an ordinary baseline. X_eTaL-libraries' Check states the
properties: a sort's output is ordered (`'& r_/ 2 '<= n_wise s`), has
the same items with the same counts, and `g_rade` obeys the law
`g_rade g_rade g_rade v` = `g_rade v`.

## A8. X_eTaL-libraries as oracles

At `LIBRARIES_COMMIT`: `48 nu:g_cd 18` is 6; `nu:f_ib 10` is the first
ten Fibonacci numbers starting `1 1` (not F(10) alone); `cb:f_actorial
10` is 3628800; `2 se:k_th 5 3 9 1` is 3 (the second smallest); `1 3 5
7 9 li:b_search 7` is 4. These are the independent results the
libraries here are compared with.

## A9. A macro that reads source

A macro in a `.xtlm` file (`m:l_abeled<`, contract `## takes: code @`)
turns `"'+ s_\\ 3 1 4 1 5 9" lb:l_abeled< @` into the tuple of the
expression's source text and its value, `("'+ s_\\ 3 1 4 1 5 9", '+
s_\ 3 1 4 1 5 9)`; `scripts/xt expand` shows it (pinned as
`expand-a9-macro-use`). Writing text back into a string literal means
escaping `\` and `"`, done with X_eTaL-libraries' Strings
`t:r_eplace` inside the macro file. This is the kind of job plan A8
keeps macros for; nothing in Saga 1 needs one yet.

## A10. The clock

`[]TS` is the local time stamp (year to millisecond, 7 numbers), read
each time it is used; differences of the time of day give a rough
duration inside a program. Real timings are taken outside the program
(`scripts/audit-timing.sh`), as plan A4 keeps instrumented and timed
runs apart.

## A11. A tuple pattern rebinds

Found writing the Prefix demo (after the audit): `a := 1` then `(a, c)
:= (3, 4)` leaves a at 3 with no error, though `x := 5` then `x := 6`
is `error[rebind]`. The probe pins today's behavior; when X_eTaL
refuses the pattern, the baseline changes and ask X3 is landed. Until
then, every pattern here binds names not yet bound.

## A12. A window of a comparison

Found writing Sorting's `so:s_orted?` (after the audit): `2 '<= n_wise
v`, whether each neighbor pair is in order, gives `1 0` for `1 3 2`,
but for Floats or Chars the program is refused when it is type
checked (`error[type-mismatch]: expected Int, found Float`): `n_wise`
takes a function `a -> a -> a`, and a comparison's result, 0 or 1, is
an Int whatever it compares. That is by design: `n_wise` folds f over
each window (`3 'f n_wise` is `a f (b f c)` per window), so f's result
must be the items' type. The order check is two `d_rop`s compared,
`'& r_/ (-1 d_rop v) <= 1 d_rop v`, for every ordered type: the array
idiom, not a workaround. Ask X4 was dropped on review; the probe stays
pinned, as the designed behavior.

## Nothing blocks Saga 1

Every library of Saga 1 can be written at these pins. The two asks
change what the pages say (space of iterative processes, time of
textbook writes), not what can be built.
