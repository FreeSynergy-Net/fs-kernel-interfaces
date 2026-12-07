//! The conformance kit of a proof table: [`run_proofs`], one row per row named in the head of `object::proof`.
//!
//! Pattern: Template Method (the rows are fixed) + Abstract Factory ([`ProofFixture`] makes one [`ProofWorld`] per link
//! mode, filled in by each implementation). Test equipment: only with the cargo feature `conformance`.
//!
//! What a green run does NOT show, said here so nobody reads more into it:
//! - the kit sees the implementation only through its fixture. A fixture that reports door steps, written texts or its
//!   routing from somewhere else than the real code proves nothing;
//! - "timing class" is read as "the same door steps"; no clock is measured;
//! - that the socket world really crosses a socket, and that its peer check holds;
//! - rule 7 (256 bit, found by hash). "Too old" is read as: dead after [`OLD`].

mod check;
mod fixture;
mod rows_caller;
mod rows_door;
mod rows_life;

pub use self::check::{PROOF_ROWS, ProofFailure, ProofReport, run_proofs};
pub use self::fixture::{
    LinkMode, OLD, Pending, ProofFixture, ProofScene, ProofSeat, ProofWorld, WrittenDown,
};
