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
//! * [`Operator`] - the parent of a family of pure objects with a stable [`OperatorKind`] and [`OperatorVersion`]; its children
//!   [`Filter`] (three values, [`Answer`]), [`Transformer`], [`Router`] (exactly one output), [`Distributor`] (a list of
//!   recipients, nothing sent) and [`Aggregator`] (trait only). A refusal is an [`OperatorNo`]: who said no, and a code.
//!   ALL five kinds are operators, and an operator is a GATE: a fixed position on ONE level (neither upper nor lower). Information
//!   goes in and is then changed (transform), held for a short time (aggregate), destroyed, or passed on; in every way something
//!   goes in and something, or nothing, comes out. A gate never moves information to another level: the workflow is the bus that
//!   carries information between levels, upward.
//!
//! * [`Condition`] - ONE name for a pure question about an object: `Some(true)`, `Some(false)` or `None` (null). The filter kind of
//!   the family is the filter kind of it; [`Check`] is a condition built into an object kind and sealed (null refuses). No
//!   conversion between [`Answer`] and a condition.
//!
//! Deliberately not here: no state inside a rule, no runtime, no stream, no effect, no enforcement of rights (the door
//! enforces; this only describes answers) and no rule that says yes to everything.
//!
//! Pattern: Specification as a Composite with a Null Object - one rule is one object. Deviation: four answers instead of
//! two, each carrying an object. The combinators are objects of the same traits.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod abstain;
mod aggregator;
mod all;
mod answer;
mod any;
mod both;
mod check;
mod condition;
mod contrary;
mod decide;
mod decide_async;
mod distributor;
mod either;
mod filter;
mod first_says;
#[cfg(feature = "conformance")]
pub mod kit;
mod name_form;
mod need_key;
mod needed;
mod not;
mod operator;
mod operator_kind;
mod pending;
mod problem_kind;
mod ready;
mod reason_code;
mod reasons;
mod request;
mod router;
mod ruling;
mod ruling_logic;
mod status;
mod then;
mod transformer;
mod why;

pub use abstain::Abstain;
pub use aggregator::Aggregator;
pub use all::All;
pub use answer::Answer;
pub use any::Any;
pub use both::Both;
pub use check::{BuiltIn, Check, CheckRefused};
pub use condition::Condition;
pub use contrary::{ConditionHeld, Contrary};
pub use decide::Decide;
pub use decide_async::{DecideAsync, Deciding};
pub use distributor::Distributor;
pub use either::{Either, Stage};
pub use filter::Filter;
pub use first_says::FirstSays;
pub use name_form::DOTTED_NAME_MAX;
pub use need_key::NeedKey;
pub use needed::Needed;
pub use not::Not;
pub use operator::{Operator, OperatorNo};
pub use operator_kind::{OperatorKind, OperatorVersion};
pub use pending::Pending;
pub use problem_kind::ProblemKind;
pub use ready::Ready;
pub use reason_code::ReasonCode;
pub use reasons::Reasons;
pub use request::{Accepted, CONFIRM, Declined, NO_SAY, Refusal, RequestAnswer, ask, asks_confirm};
pub use router::{ROUTER_AMBIGUOUS, ROUTER_NONE, Router};
pub use ruling::Ruling;
pub use status::Status;
pub use then::Then;
pub use transformer::Transformer;
pub use why::Why;
