//! `FakeProposals`: an in-memory provider of `ProposalSource` and `IntentQuantity` for tests of the market and the
//! frontends.
//!
//! Pattern: Fake (test double) behind the Repository trait; one shared state, the asker is the seat (`act_as`).
//! Deviation from a full provider: no pricing checks, no `published` time, times are a counter.
//!
//! Files (each <= 300 lines): `state.rs` (the type, the seat, the helpers), `source.rs` (`ProposalSource`),
//! `quantity.rs` (`IntentQuantity`), `fixture.rs` (the fake as its own conformance fixture).

mod fixture;
mod quantity;
mod source;
mod state;

pub use state::FakeProposals;
