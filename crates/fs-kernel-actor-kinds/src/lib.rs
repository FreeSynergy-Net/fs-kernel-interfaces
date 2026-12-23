//! The contract of actor kinds: who or what can act, as a graph of kinds that extend each other.
//!
//! * [`ActorKind`] - one kind; it names its parents and declares only its difference. [`Ability`] - one thing a kind can or
//!   never can be; [`KindRule`] - one rule of a kind for one command.
//! * [`ActorFacts`] - what the home module tells a rule about one actor; [`Step`] - what is about to happen.
//! * [`KindDirectory`] - the resolved graph: [`ResolvedKind`], [`ActorFilter`], [`KindGraph`]; [`KindRulings`] rules on it, also on a change of kind
//!   ([`KindChange`]).
//! * [`KindRuling`] - what a rule says, a `Ruling` of the decision standard: yes (with [`Warnings`]) or no (with what is
//!   [`Missing`], every one of them). Questions about a kind are answered with its `Answer`: `Open` for an unknown kind.
//!
//! Deliberately not here: no kind, no storage, no building of the graph, no merge of the parents (that is the
//! library behind [`KindDirectory`]), no law, and no right - an ability only narrows, the door grants.
//!
//! Pattern: Registry + Template Method over an `extends` graph - each kind answers for itself and asks its parents only for
//! what it does not declare. [`ActorKindKey`] is not `fs_kernel_types::contract_name::KindKey` (the key of a kind of OBJECT, first
//! part of its command keys).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod ability;
mod change;
pub mod consent;
mod consequence;
mod directory;
mod facts;
mod filter;
mod graph;
mod has_kind;
mod keys;
mod kind;
mod resolved;
mod rule;
mod ruling;
mod rulings;
mod standard;
mod step;

#[cfg(feature = "conformance")]
pub mod conformance;

pub use ability::{Ability, AbilitySays, Binding, Says};
pub use change::KindChange;
pub use consequence::{Consequence, LawyerCheck, Source, Warnings};
pub use directory::KindDirectory;
pub use facts::{ActorFacts, MemberCount, StateHeld};
pub use filter::ActorFilter;
pub use graph::{Extends, KindGraph};
pub use has_kind::HasActorKind;
pub use keys::{ACTOR_KEY_MAX, AbilityKey, ActorKindKey, HomeKey, StateKey, TextKey, TrackKey};
pub use kind::ActorKind;
pub use resolved::ResolvedKind;
pub use rule::KindRule;
pub use ruling::{KindRefused, KindRuling, Missing};
pub use rulings::KindRulings;
pub use standard::As2Actor;
pub use step::Step;
