//! Conformance rules of `proposals`, runnable against any provider of `ProposalSource` and `IntentQuantity` (the
//! fake, later the module `proposal`).
//!
//! Pattern: Template method (a fixed list of rules, each one checked against the provider under test).
//!
//! `run_conformance` takes a [`ConformanceFixture`]: the provider, plus the seat (who asks), which the fixture
//! extends from `fs-fixture-kit`. There is no clock in this contract, so there is no clock hook. It seeds its own
//! data through the trait (names `zzconf-...`), so it works on an empty or a filled provider. A thing a fixture
//! cannot offer makes the rules that need it SKIPPED, never passed.
//!
//! Files (each <= 300 lines): `fixture.rs`, `cx.rs` (report, helpers), `scenes.rs` (drafts), `rules_read.rs`
//! (capabilities, `get`, visibility, `search`), `rules_write.rs` (`create`, `edit`, `set_state`, `delete_draft`,
//! Null object), `rules_quantity.rs` (`IntentQuantity`).

mod cx;
mod fixture;
mod rules_quantity;
mod rules_read;
mod rules_write;
mod run;
mod scenes;

pub use fixture::ConformanceFixture;
pub use fs_fixture_kit::Report;
pub use run::run_conformance;
