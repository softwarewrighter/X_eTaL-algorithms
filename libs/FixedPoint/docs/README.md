# FixedPoint

Functions as arguments and results, after section 1.3 of *Structure
and Interpretation of Computer Programs*. A fixed point of f is an x
with f(x) = x; many numerical methods are a search for one: start from
a guess and apply f until the guess stops changing. The library's
functions take functions (a quoted built-in, user function or lambda)
and build new ones from them, and X_eTaL infers their types; no macro
is needed for any of it.

```
"fx:" u_se< "FixedPoint"
```

Put each library's `src/` directory on `XETAL_PATH` (`scripts/xt`
does; see the [README](../../../README.md)); `fx:` is the recommended
alias. Live: [the FixedPoint page](https://softwarewrighter.github.io/X_eTaL-algorithms/fixed-point/).

Numbers are Floats. A search stops when two guesses are within 1e-10,
or after 1000 steps (100 when traced) whether it has settled or not.

## Functions

### Fixed points

| Function | Type | What |
| -------- | ---- | ---- |
| `'f fx:f_ixedPoint guess` | `(Float -> Float) -> Float -> Float` | f applied from guess until the guess stops changing |
| `'f fx:f_ixedPointTrace guess` | `(Float -> Float) -> Float -> (Float, Float, Int)` | traced: (last guess, every guess as a row from the first, (steps, 1 if settled else 0)) |
| `'f fx:a_verageDamp x` | `(Float -> Float) -> Float -> Float` | the mean of x and f x: f damped, with the same fixed points |

### Applications

| Function | Type | What |
| -------- | ---- | ---- |
| `fx:s_qrt x` | `Float -> Float` | the square root: the fixed point of y -> x / y, damped |
| `fx:s_qrtTrace x` | `Float -> (Float, Float, Int)` | the damped search traced |
| `fx:s_qrtUndampedTrace x` | `Float -> (Float, Float, Int)` | the search without damping, traced: it swings 1, x, 1, x, ... and never settles |
| `fx:c_ubeRoot x` | `Float -> Float` | the cube root: the fixed point of y -> x / y^2, damped |
| `fx:g_olden @` | `Unit -> Float` | the golden ratio: the fixed point of x -> 1 + 1 / x |

### Newton's method and the half-interval method

| Function | Type | What |
| -------- | ---- | ---- |
| `'g fx:d_eriv x` | `(Float -> Float) -> Float -> Float` | the derivative of g at x, numerically (a step of 1e-7) |
| `'g fx:n_ewtonStep x` | `(Float -> Float) -> Float -> Float` | one Newton step, x - g(x) / g'(x) |
| `'g fx:n_ewton guess` | `(Float -> Float) -> Float -> Float` | a zero of g: the fixed point of the Newton step |
| `'g fx:n_ewtonTrace guess` | `(Float -> Float) -> Float -> (Float, Float, Int)` | Newton's method traced |
| `fx:s_qrtNewton x` | `Float -> Float` | the square root as the zero of y^2 - x, from 1.0 |
| `'g fx:h_alfInterval (a, b)` | `(Num a, Num b) => (Float -> a) -> (Float, Float) -> (Float, b)` | a zero of g between a and b by halving until narrower than 1e-10: (the zero, the halvings); ends with the same sign are refused, `error[same-signs]` |

## Examples

From `../tests/basics.xtl`:

```
      'c_os fx:f_ixedPoint 1.0
0.7390851332451103
      fx:g_olden @
1.618033988738303
      (r, guesses, counts) := fx:s_qrtTrace 2.0
      guesses
               1.0
               1.5
1.4166666666666665
1.4142156862745097
1.4142135623746899
 1.414213562373095
      counts
5 1
      (u, swings, ucounts) := fx:s_qrtUndampedTrace 2.0
      6 t_ake r_avel swings
1.0 2.0 1.0 2.0 1.0 2.0
      ucounts
100 0
      's_in fx:h_alfInterval (2.0, 4.0)
(3.1415926536137704, 35)
```

Functions are passed quoted. A function built from another is passed
as a quoted lambda: `'{ y -> '{ z -> x / z } fx:a_verageDamp y }` is
the damped search step for the square root of x (a parenthesized
partial application cannot be quoted, `error[bad-quote]`; a lambda, or
a name bound to the partial application, can).

## Laws

Checked in `../tests/laws.xtl` (10 checks), on 30 seeded random x from
0.01 to 1000:

- both square roots equal the built-in `s_qrt` (within 1e-9 relative);
  cube roots cubed give x back;
- the golden ratio equals (1 + sqrt 5) / 2 and satisfies g = 1 + 1 / g;
  `cos p = p` for cosine's fixed point;
- the damped search settles within 30 steps for every x; the undamped
  one never settles in 100, swinging between 1 and x;
- Newton's method reaches the square root of 2 in fewer steps than
  halving, which takes at most 35 halvings to narrow 2 to under 1e-10;
- the half-interval method finds the zero of 20 random lines; the
  numerical derivative of x^2 at 3 is within 1e-5 of 6.

## Limits

- Tolerance 1e-10 between successive guesses is not 1e-10 from the
  answer: a slowly converging search (the golden ratio's) stops about
  1e-11 short.
- A search that does not settle stops after its step limit and returns
  its last guess; the traced form says whether it settled.
- Each step is a self-call, one stack frame (see
  [`docs/audit.md`](../../../docs/audit.md) A2); the step limits keep the
  depth small.

## Demos

- [`demos/roots.xtl`](../demos/roots.xtl): cosine's fixed point, the
  undamped square-root search swinging, the damped one settling, the
  cube root and the golden ratio, Newton's method on x^3 - 2x - 5, and
  pi as a zero of sine by halving.

## Provenance

Written for X_eTaL-algorithms. The methods and examples (cosine's
fixed point, x^3 - 2x - 5, the golden ratio) follow SICP section 1.3;
the code and explanations here are original.
