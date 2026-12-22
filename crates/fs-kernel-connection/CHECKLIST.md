# Open work: fs-kernel-connection

- [ ] Trait review by the advisors (level 3) of `Fetch`, `AddressRule` and the kit rows before any implementation is built on them (security module: FULL review before V1).
- [ ] The HTTP implementation `fs-connection-http` (one HTTP client, behind the egress layer): resolve once, check every address with `AddressRule`, connect to exactly that address, re-check every redirect (M-c), certificate checks never off (M-d), no cookie jar, no credential, no Referer, no proxy credentials (M-e); it runs the kit.
- [ ] The egress layer and the gate "no HTTP client outside the implementation" (old-stock list of crates that pull a client today, may only shrink).
- [ ] The `Limiter` port (Rev 5 says every call is admitted by it): today `Ctl` carries only the limiter's answer (`LimiterHint`).
- [ ] Parameter members beyond cell, tile and date window (a new member is a new line in `ParamMember`, nothing else changes).
- [ ] The entry records (`ServiceAccount` with way `public`, `provides`, endpoint template, `format`, `licence`): this crate has `SourceSheet` (hosts and limits) only.
- [ ] The `fs_kernel_events::ssrf::refusal` adapter gets `#[deprecated]` when the feed code of fs-events moves onto `AddressRule` directly.
- [ ] Decide whether the old `fs_kernel_events::ssrf::refusal` is deprecated now (the checklist line of the interfaces repo says "deprecated re-export for one release") or stays as the feed adapter.
- [ ] The kit rows for DNS rebinding (resolve once, connect to the checked address) need a real implementation to run against; the fake only records the resolved addresses.
- [ ] Platform check: `wasm32-unknown-unknown` compiles; `wasm32-wasip2` is not yet checked on the build machine (target not installed).
- [ ] Release: tag together with the next additive interfaces version; the crate is `publish = ["freesynergy"]`.
- [ ] Swap the range table of `is_global` for std's `IpAddr::is_global` once it is stable (then the table and its tests go).
