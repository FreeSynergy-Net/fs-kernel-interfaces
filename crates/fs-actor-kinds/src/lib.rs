//! The contract of actor kinds: who or what can act, as a graph of kinds that extend each other.
//!
//! * [`ActorKind`] - one kind; it names its parents and declares only its difference. [`Ability`] - one thing a kind can or
//!   never can be; [`KindRule`] - one rule of a kind for one command.
//! * [`ActorFacts`] - what the home module tells a rule about one actor; [`Step`] - what is about to happen.
//! * [`KindDirectory`] - the resolved graph: [`ResolvedKind`], [`ActorFilter`], [`KindGraph`].
//! * [`KindRuling`] - what a rule says: yes (with [`Warnings`]) or no (with what is [`Lacking`]).
//!
//! Deliberately not here: no kind, no storage, no building of the graph, no merge of the parents or of rulings (that is the
//! library behind [`KindDirectory`]), no law, and no right - an ability only narrows, the door grants.
//!
//! Pattern: Registry + Template Method over an `extends` graph - each kind answers for itself and asks its parents only for
//! what it does not declare. [`ActorKindKey`] is not `fs_types::contract_name::KindKey` (the key of a kind of OBJECT, first
//! part of its command keys).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod ability;
mod directory;
mod facts;
mod filter;
mod graph;
mod keys;
mod kind;
mod resolved;
mod rule;
mod ruling;
mod standard;
mod step;

#[cfg(feature = "conformance")]
pub mod conformance;

pub use ability::{Ability, AbilitySays, Binding, Says};
pub use directory::KindDirectory;
pub use facts::{ActorFacts, MemberCount, StateHeld};
pub use filter::{ActorFilter, Held};
pub use graph::{Extends, KindGraph};
pub use keys::{ACTOR_KEY_MAX, AbilityKey, ActorKindKey, StateKey, TextKey, TrackKey};
pub use kind::ActorKind;
pub use resolved::ResolvedKind;
pub use rule::KindRule;
pub use ruling::{Consequence, KindRuling, Lacking, LawyerCheck, Missing, Source, Warnings};
pub use standard::{As2Actor, Home};
pub use step::Step;
