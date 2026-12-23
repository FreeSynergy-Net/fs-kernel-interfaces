//! The conformance kit of the vault access: [`run_vault_access_conformance`] (rows K1 to K13 of the part B review) and the fake vault that passes it.
//!
//! Pattern: Template Method (a fixed list of rows) + Abstract Factory ([`VaultFixture`] opens a vault over a [`VaultWorld`]). Every row
//! is negative unless marked; whatever is not clearly the expected answer is a failure, and a panic is a failure of the row.
//!
//! What a green run does NOT show: that the real service reads its catalog from signed data, that the socket is closed to other
//! users (T11), that the same-user limit holds (it does not: D8), or anything about the wire. K11 (schema rows) is the fs-mcp test
//! `vault_gives_nothing`. The unreadable-facts half of K2 has no object to ask yet (card in CHECKLIST.md).
//!
//! Files: `fixture.rs` (world and fixture), `fake.rs` (the fake and its flaws), `fake_access.rs` (its access), `fake_state.rs` (its state), `world.rs` (the stamps and
//! the standard world), `rows_service.rs`, `rows_host.rs`, `rows_values.rs` (the rows).

mod fake;
mod fake_access;
mod fake_state;
mod fixture;
mod rows_catalog;
mod rows_host;
mod rows_input;
mod rows_service;
mod rows_values;
mod rows_words;
mod run;
mod world;

pub use fake::{FakeFixture, FakeFlaw, FakeRules, FakeVault};
pub use fixture::{OpenVault, VaultFixture, VaultWorld, WorldEntry};
pub use rows_catalog::run_catalog_reader_conformance;
pub use rows_words::run_word_matcher_conformance;
pub use run::run_vault_access_conformance;
pub use world::{Sender, Starter, canary_value, sender_stamp, standard_world, starter_stamp};
