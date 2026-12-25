//! The contract `guard` of FreeSynergy (skeleton): the brake on what an AI does, as values and ONE decision.
//!
//! * [`Gate`] - the decision. A `DecideAsync` over a [`CallAsk`] (who, which program, which [`RiskClass`], how sensitive)
//!   that answers [`Allowance`] (yes), [`Refused`] (no, a `Why`), or not-yet waiting for [`PERSON_ANSWER`] (ask the person).
//!   Enforced once, in the door; nothing here enforces anything.
//! * [`RiskClass`] - reused from `fs-kernel-risk` (also at the old path of `fs-kernel-mcp`), the ONE runtime risk vocabulary; [`RiskClass::releasable`] is its fact
//!   (a security floor). There is no second enum here.
//! * [`GuardMethod`] - the nine words of the signed protocol, shared by every signer and verifier (a closed set, `ALL`, `served_word`).
//! * Values: [`ParticipantName`], [`CallId`], [`Release`] (was `AiGrant`), [`GuardMode`] (unset reads Stopped),
//!   [`Sensitivity`] (unknown counts as marked), [`Allowance`], [`Refused`] with its [`GuardReason`].
//! * Feature `conformance`: [`conformance::run_gate_conformance`] (the rules every gate must pass) and
//!   [`conformance::FakeGate`] (the in-memory gate that passes them).
//!
//! * [`door`] - the guard of the door (a filter in security mode, allow-list only, no NOT), its registry trait, the guard step and
//!   the pass. New types live in this module because the name `Refused` of the root is taken; flattened when the old types move out.
//!
//! Deliberately not here (later parts of the same contract, named in the name table of the guard split): `Guard` (admin
//! face), `GuardState`, `GuardProof`, `Arguments`, `SensitivityLookup`, `DestinationLookup`, `StopReport`, `EngineGuard`;
//! no state machine, no storage, no engine (the module `fs-operators-guard-actors`), and no wire schema (an interface in
//! `messenger.capnp` comes only when a non-Rust consumer needs it).
//!
//! Pattern: Specification (the gate is one `DecideAsync` rule) + Value Object (every argument and answer is a checked
//! object, never a bare string or flag). Deviation: the question itself is module state (the stored tool call keyed by
//! [`CallAsk::call`]); the gate only says "ask".

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod allowance;
mod ask;
pub mod door;
mod gate;
mod ids;
mod method;
mod mode;
mod refused;
mod release;
mod sensitivity;

#[cfg(feature = "conformance")]
pub mod conformance;

pub use allowance::Allowance;
pub use ask::CallAsk;
pub use fs_kernel_risk::{Mark, RiskClass};
pub use gate::{Gate, PERSON_ANSWER, person_answer};
pub use ids::{CallId, ParticipantName};
pub use method::{GuardMethod, ServedWord, UnknownMethod};
pub use mode::GuardMode;
pub use refused::{GuardReason, Refused};
pub use release::{NotReleasable, Release};
pub use sensitivity::Sensitivity;
