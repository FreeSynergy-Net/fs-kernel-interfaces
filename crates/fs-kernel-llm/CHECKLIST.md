# Open work: fs-kernel-llm

- [ ] Paper table (release head): check the contract against the Anthropic Messages API and one OpenAI-compatible API (tool ids, tool results, streaming deltas, stop reasons). Written by another helper into docs/.
- [ ] `fs-kernel-llm` goes on security-list.toml in its first release wave (SECURITY class).
- [ ] The real `ToolGate` is C5's host; adapters (`fs-lib-llm-*`) are the only planned dependents (list in `tests/reverse_edge.rs`).
- [ ] Decide with the vault family: the type of the key reference an adapter resolves (the contract holds none).
- [ ] Release: first release as part of the per-crate wave; the crate is `publish = ["freesynergy"]`.
- [ ] Decision where the paper was silent: a money cap absent from every source (account, settings, permit profile, shared account cap) used to mean "no money cap", which let a PRICED model spend without bound. Now: a priced model with no money cap stops with `Stop(Budget(Money))` before anything is sent (rows 18 to 20); an unpriced model is safe only when LOCAL: it costs zero and runs with or without a cap (rows 19, 25), while an unpriced REMOTE model is refused with or without a cap (`PriceMissing`, a remote price we lack is unknown, never free; rows 26, 27). Closed: a free local model under a cap runs (yes).
- [ ] Decision: a price with a cache-read rate but no cache-write rate is half-priced and cannot be reserved (`PriceMissing`, row 24). A price with NO cache rate at all means "the model bills no cache separately": a catalog entry of a provider that bills cache writes MUST carry both rates (catalog check for the adapter cut).
- [ ] Wall time is checked only at poll boundaries (before each `next`), never while a poll waits: the host's timeout is the hard bound. The adapter cut must run every turn under a host timeout.
- [ ] N1, adapter cut: `TurnMessage` has calls but no results; only the previous group passes `results_for`. Earlier groups must go back through the same filter, because providers refuse a tool_use without its result. To be settled in the adapter cut (a result per call in the history, each through the not-for-remote check).
- [ ] `ToolValue` parts: the host fills `with_part` for every nested record, list member and kind-carrying reference of a result; a part it leaves out is a part the rule cannot see.
