# Open work: fs-kernel-llm

- [ ] Paper table (release head): check the contract against the Anthropic Messages API and one OpenAI-compatible API (tool ids, tool results, streaming deltas, stop reasons). Written by another helper into docs/.
- [ ] `fs-kernel-llm` goes on security-list.toml in its first release wave (SECURITY class).
- [ ] The real `ToolGate` is C5's host; adapters (`fs-lib-llm-*`) are the only planned dependents (list in `tests/reverse_edge.rs`).
- [ ] Decide with the vault family: the type of the key reference an adapter resolves (the contract holds none).
- [ ] Release: first release as part of the per-crate wave; the crate is `publish = ["freesynergy"]`.
