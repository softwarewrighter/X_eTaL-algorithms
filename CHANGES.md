# Changes

Every commit, newest first, grouped by day. Times are Pacific, as
committed.

Categories: `feat` new capability, `fix` a bug or wrong behavior,
`refactor` structure without behavior change, `test` tests only,
`build` build and tooling, `lib` a library or a change to one, `docs`
documentation, `plan` saga planning and reordering, `chore`
agentrail bookkeeping (step complete, saga archive), `vendor` a move
of the pinned X_eTaL, X_eTaL-libraries or X_eTaL-data-structures.

## 2026-11-28

- 09:00 `docs` The dependency on X_eTaL-data-structures formalized in docs/xetal-data-structures-asks.md: contract C1-C9 (one-way direction; use through exported functions only, never the representation; concrete types, no dispatch; X_eTaL-libraries' layout; the pin in DATA_STRUCTURES_COMMIT cloned into work/data-structures by a scripts/data-structures.sh to come; search path order; same or compatible X_eTaL commit; local stand-ins only as private h: helpers named in the ask and deleted when it lands; breaking changes found and recorded at a pin move), a status table with the step each ask is needed by, and the asks in detail with operations, laws and acceptance tests: DS0 pinnable libraries, DS1 queue, deque and stack, DS2 priority queue, DS3 union-find, DS4 graph representations, DS5 the shared trace shape and visualizers (renumbered from DS0-DS3). Plan and CLAUDE.md cite the contract; the advanced-sorts and windows step prompts name their DS asks.
- 08:45 `docs` README laid out as X_eTaL-demos' is: the logo (images/, copied from X_eTaL-demos with its favicon), the live-explorer banner (marked not published yet), Start here (what X_eTaL is; why algorithms test the array way of thinking), the ecosystem table, Documentation, Development, Related Projects, Links, then Copyright and License (COPYRIGHT and LICENSE tracked since the scaffold, identical to X_eTaL-demos').
- 08:25 `plan` A live page early (the user's choice): a new Saga 1 step 4, pages-shell, right after the Processes library: a Rust/Yew/WASM page running the pinned X_eTaL and Processes in the browser, published as the gh-pages branch (port 8492 locally), a browser check in the gate. Later steps renumbered (prefix 5 ... release 11); decision A12 rewritten (was: pages last, in Saga 5); Saga 5 now grows this shell into the explorer.
- 08:05 `chore` Complete step 1 (setup).
- 08:05 `build` Scaffold the repository after X_eTaL-demos, X_eTaL-libraries and X_eTaL-FBP: CLAUDE.md (agentrail briefing plus this repository's policy; AGENTS.md links to it), README with copyright and license (MIT, as COPYRIGHT and LICENSE), this file, justfile and scripts (xetal pinned at bee71d5 in XETAL_COMMIT, X_eTaL-libraries at c7e812e in LIBRARIES_COMMIT, both cloned into the ignored work/; scripts/xt puts libs/*/src then the pinned libraries on XETAL_PATH; reg-rs library tests, run, demo, types, new-lib with templates/Library, the gate, the American spelling check), .gitignore, .cargo/config.toml, pyproject.toml and uv.lock (stdlib only). docs/plan.md from the research (docs/research.pdf, archival): decisions A1-A12 (X_eTaL implements; libraries; textbook, functional and array forms; execution recorded as values; processes as data; laws as tests; no unverified claims; functions before macros; no dispatch; pins; asks; pages after libraries), the research's 30 modules mapped to six sagas, Saga 1 (foundations, 10 steps), open questions Q1-Q5. docs/xetal-asks.md (none yet) and docs/xetal-data-structures-asks.md (DS0-DS3: publish pinnable libraries; queues and heaps; graph representations and union-find; the shared trace shape and visualizers). The agentrail saga algorithms-foundations. Port 8492.
- 07:43 `chore` Initial commit: an empty README.
