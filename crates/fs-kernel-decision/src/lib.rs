//! The decision standard: a rule is an object, the given objects go in, ONE [`Ruling`] comes out.
//!
//! * [`Decide`] - a rule over objects the caller already has; [`DecideAsync`] - a rule that must read facts first.
//!   [`Ready`] is the adapter that uses a `Decide` where a `DecideAsync` is wanted.
//! * [`Ruling`] - the four answers: yes (with the result), no (with the reason), nothing (no say), not yet ([`Pending`]).
//! * [`Why`] - what a no is: its [`ProblemKind`] (with a [`Status`]) and its [`ReasonCode`].
//! * [`Needed`] ([`NeedKey`]) - one thing a not-yet waits for.
//! * [`Answer`] - the three-valued projection of a ruling, the logic of the conditions of `fs-kernel-interfaces`.
//! * [`RequestAnswer`] - the answer to a request, a name for `Ruling<Accepted, Refusal>`; [`ask`] asks first (need [`CONFIRM`]).
//! * [`All`], [`Any`], [`Both`], [`Not`], [`Then`], [`FirstSays`] - rules made of rules, each a rule of both kinds;
//!   [`Abstain`] is the rule with no say. Their reasons: [`Reasons`], [`Either`] ([`Stage`]), [`Contrary`].
//!
//! Deliberately not here: no state inside a rule, no runtime, no stream, no effect, no enforcement of rights (the door
//! enforces; this only describes answers) and no rule that says yes to everything.
//!
//! Pattern: Specification as a Composite with a Null Object - one rule is one object. Deviation: four answers instead of
//! two, each carrying an object. The combinators are objects of the same traits.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod abstain;
mod all;
mod answer;
mod any;
mod both;
mod contrary;
mod decide;
mod decide_async;
mod either;
mod first_says;
#[cfg(feature = "conformance")]
pub mod kit;
mod name_form;
mod need_key;
mod needed;
mod not;
mod pending;
mod problem_kind;
mod ready;
mod reason_code;
mod reasons;
mod request;
mod ruling;
mod ruling_logic;
mod status;
mod then;
mod why;

pub use abstain::Abstain;
pub use all::All;
pub use answer::Answer;
pub use any::Any;
pub use both::Both;
pub use contrary::{ConditionHeld, Contrary};
pub use decide::Decide;
pub use decide_async::{DecideAsync, Deciding};
pub use either::{Either, Stage};
pub use first_says::FirstSays;
pub use name_form::DOTTED_NAME_MAX;
pub use need_key::NeedKey;
pub use needed::Needed;
pub use not::Not;
pub use pending::Pending;
pub use problem_kind::ProblemKind;
pub use ready::Ready;
pub use reason_code::ReasonCode;
pub use reasons::Reasons;
pub use request::{
    Accepted, CONFIRM, Declined, NO_SAY, Refusal, RequestAnswer, ask, asks_confirm,
};
pub use ruling::Ruling;
pub use status::Status;
pub use then::Then;
pub use why::Why;
