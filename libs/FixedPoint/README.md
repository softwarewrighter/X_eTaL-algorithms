# FixedPoint

Functions as arguments and results, after SICP section 1.3: fixed
points found by applying a function until the guess stops changing,
average damping to make a swinging search settle, Newton's method as a
fixed point, and the half-interval method; the square root, the cube
root and the golden ratio as applications. Every method is a plain
function taking functions.

```
"fx:" u_se< "FixedPoint"
'c_os fx:f_ixedPoint 1.0                    # 0.7390851332451103
'{ y -> (y * y) - 2.0 } fx:n_ewton 1.0      # 1.4142135623730951
```

Live: [the FixedPoint page](https://softwarewrighter.github.io/X_eTaL-algorithms/fixed-point/)
(choose x: four ways to its square root).

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the library, `FixedPoint.xtl` |
| [`docs/`](docs/README.md) | the reference: every function, its type, examples, laws, limits |
| [`demos/`](demos/) | `roots.xtl`: fixed points, damping, Newton, halving |
| [`tests/`](tests/) | reg-rs baselines: basics, the laws (seeded random inputs; the built-in `s_qrt` and closed forms as oracles), the same-signs refusal, the pinned export types (`types.rgt`) and the demo |

```bash
just demo FixedPoint        # run its demo
just run FixedPoint         # run its test programs
just test-lib FixedPoint    # check every baseline
```
