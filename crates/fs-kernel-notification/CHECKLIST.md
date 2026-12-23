# Open work: fs-kernel-notification

- [ ] The facade `Notifications` (observers with a lifetime, `tell`/`ask`/`close`, answers from outside checked against the ids it issued), `Policy` (the form rule as settings) and `Remembers` over `fs_settings::Settings` move next to the settings lib (C5) or into `fs-forms-run` (C14 decides); they build on this crate.
- [ ] fs-kernel-components deletes `crates/fs-kernel-notification` in the same release in which `fs-forms-run` switches to this crate.
- [ ] The starter's `Tell` becomes an adapter on the facade (cut A4).
- [ ] Platform check: `wasm32-unknown-unknown` and `wasm32-wasip2` compile (the crate has no OS code, no sockets, no clock).
- [ ] Release: first release as part of the per-crate wave; the crate is `publish = ["freesynergy"]`.
