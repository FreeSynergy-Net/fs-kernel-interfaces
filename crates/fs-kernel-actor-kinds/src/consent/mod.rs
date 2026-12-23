//! The consent proof: the record a door keeps of what a person saw and agreed to, the one digest function that binds the word and
//! its exact arguments, and the refusal codes.
//!
//! Authenticity and single use are DOOR STATE, not properties of a value: a value can be cloned, serialized or sent from the
//! runner to the door, so the door issues a random [`ProofId`], keeps the [`ConsentRecord`] in its own store, and looks it up and
//! marks it spent in one transaction (a second check is `Spent`, an unknown id is `Missing`). This crate holds only the record,
//! the pure comparison [`ConsentRecord::matches`], the digest and the codes; it has no consuming `check(self)` and no sealed
//! trait, because neither could stop another crate from minting or copying a value.
//! A record is trusted only when it is read from the door's own store; a record that travelled proves nothing.
//!
//! Pattern: Value Object + Specification - the record and the digest are values, [`ConsentRecord::matches`] is a pure rule
//! over them; the store, the standing of the consenter and the spending belong to the door (Repository there).

mod digest;
mod lifetime;
mod names;
mod record;

pub use digest::{ArgPart, ArgsDigest, DigestError};
pub use lifetime::{
    CONSENT_LIFETIME_CAP_MINUTES, CONSENT_LIFETIME_DEFAULT_MINUTES, ConsentLifetime,
};
pub use names::{RunName, StepName};
pub use record::{ConsentAsk, ConsentRecord, ConsentRefusal, ProofId, ProofIdError};
