//! The conformance kit of a proof table: [`run_proofs`], one row per row named in the head of `object::proof`.
//!
//! Pattern: Template Method (the rows are fixed) + Abstract Factory ([`ProofFixture`] makes the [`ProofWorld`]s of each
//! link mode, filled in by each implementation). Test equipment: only with the cargo feature `conformance`.
//!
//! What a green run does NOT show, said here so nobody reads more into it:
//! - the kit sees the implementation only through its fixture. A fixture that reports door steps, written texts or its
//!   routing from somewhere else than the real code proves nothing;
//! - "timing class" is read as "the same door steps"; no clock is measured;
//! - that the socket world really crosses a socket, and that its peer check holds;
//! - without a socket world ([`SocketSide::NoneUntilOe2`]) nothing about a socket, also not that `prove` and `redeem`
//!   are refused over one: the implementation tests that next to its socket link;
//! - rule 7 (256 bit, found by hash). "Too old" is read as: dead after [`OLD`].
//!
//! Behind the cargo feature `conformance`. It follows the ROWS, not semver: a new row is meant to break every fixture.

mod check;
mod fixture;
mod report;
mod rows_caller;
mod rows_door;
mod rows_life;

pub use self::check::{PROOF_ROWS, run_proofs};
pub use self::fixture::{
    LinkMode, OLD, Pending, ProofFixture, ProofScene, ProofSeat, ProofWorld, SocketSide,
    SocketWorlds, WrittenDown,
};
pub use self::report::{NO_SOCKET, ProofFailure, ProofReport, ProofSkip};
