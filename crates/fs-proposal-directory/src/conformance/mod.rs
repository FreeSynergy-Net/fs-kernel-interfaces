//! Conformance rules of `proposals`, runnable against any provider of `ProposalSource` and `IntentQuantity` (the
//! fake, later the module `proposal`).
//!
//! Pattern: Template method (a fixed list of rules, each one checked against the provider under test).
//!
//! `run_conformance` takes a [`ConformanceFixture`]: the provider, plus the seat (who asks), which the fixture
//! extends from `fs-kernel-fixture-kit`. There is no clock in this contract, so there is no clock hook. It seeds its own
//! data through the trait (names `zzconf-...`), so it works on an empty or a filled provider. A thing a fixture
//! cannot offer makes the rules that need it SKIPPED, never passed.
//!
//! Files (each <= 300 lines): `fixture.rs`, `cx.rs` (report, helpers), `scenes.rs` (drafts), `rules_read.rs`
//! (capabilities, `get`, visibility, `search`), `rules_write.rs` (Null object, order of the write groups),
//! `rules_create.rs`, `rules_state.rs`, `rules_terminal.rs` (the state table: terminal states, no skipping),
//! `rules_delete.rs`, `rules_others.rs` (`Forbidden` for a readable proposal), `rules_hidden.rs` (a proposal the
//! person may not read: `NotFound`, no existence oracle), `rules_quantity.rs` (`IntentQuantity`).

mod cx;
mod fixture;
mod rules_create;
mod rules_delete;
mod rules_hidden;
mod rules_others;
mod rules_quantity;
mod rules_read;
mod rules_state;
mod rules_terminal;
mod rules_write;
mod run;
mod scenes;

pub use fixture::ConformanceFixture;
pub use fs_kernel_fixture_kit::Report;
pub use run::run_conformance;
