# Asks for X_eTaL

Features X_eTaL-algorithms needs that X_eTaL (or X_eTaL-libraries)
does not have yet, and bugs found while building on them. This
repository does not change X_eTaL: each ask is filed here (and taken
to `../X_eTaL`), the library uses the workaround noted below or waits,
and the workaround is removed when the ask lands in the known-good
commit (`XETAL_COMMIT`, now bee71d5; X_eTaL-libraries at
`LIBRARIES_COMMIT`, now c7e812e).

Each entry: status (open, filed, landed, dropped), kind (feature, bug
or speed), which library needs it, why, a minimal repro or example,
and the workaround in use, in a table with the columns #, Status, Kind,
Ask, Libraries and Workaround.

None yet: the capability audit (plan, Saga 1 step 2) is where the
first ones will come from. Things to look for, from the research and
the plan's open questions: the cost of `a_mend` in a loop (Q1),
function arguments across a library boundary (Q2), constant-stack
tail calls (Q3), records for keyed items (stability tests), and
structured tracing hooks for the explorer (Saga 5).
