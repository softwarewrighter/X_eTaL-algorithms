# Processes

Factorial and Fibonacci as computational processes: one answer,
computed by processes of different shapes (linear recursive,
iterative, a counted loop over a state, a whole-array reduction, tree
recursion, fast doubling), and each process also returned as data, so
it can be checked and drawn.

```
"pc:" u_se< "Processes"
m_ix pc:f_actExpansion 4      # the recursive process, line by line
pc:f_actTable 4               # the iterative process, its states
```

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the library, `Processes.xtl` |
| [`docs/`](docs/README.md) | the reference: every function, its type, examples, the laws, costs and limits |
| [`demos/`](demos/) | `processes.xtl`: the processes side by side |
| [`tests/`](tests/) | reg-rs baselines: basics, the laws (checked against X_eTaL-libraries' Combinatorics and Numbers), the overflow refusal, the pinned export types (`types.rgt`) and the demo (`demo-processes.rgt`) |

```bash
just demo Processes        # run its demo
just run Processes         # run its test programs
just test-lib Processes    # check every baseline
```
