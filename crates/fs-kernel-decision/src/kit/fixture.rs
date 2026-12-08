//! What an implementor hands the kit.
//!
//! Pattern: Strategy - each implementor supplies its rule and its samples behind one trait; the rows know no rule.

use std::fmt::Debug;

use crate::{DecideAsync, Ruling, Why};

/// One sample: an input and the ruling the rule promises for it.
#[derive(Clone, Debug)]
pub struct Case<G, Y, N> {
    /// What the rule is asked about.
    pub given: G,
    /// What it promises to answer.
    pub promised: Ruling<Y, N>,
}

/// Pattern: Strategy - one implementor of the decision traits, as the kit sees it. A synchronous rule is given as
/// [`Ready(rule)`](crate::Ready).
pub trait Fixture {
    /// What the rule is asked about.
    type Given;
    /// What a yes carries.
    type Yes: Clone + Debug + PartialEq + Send + Sync;
    /// Why a no.
    type No: Why + Clone + PartialEq;
    /// The rule under test.
    type Rule: DecideAsync<Self::Given, Yes = Self::Yes, No = Self::No>;

    /// The rule.
    fn rule(&self) -> &Self::Rule;

    /// The samples; at least one.
    fn cases(&self) -> &[Case<Self::Given, Self::Yes, Self::No>];

    /// An input whose facts cannot be read; `None` for a rule that reads nothing beyond its input. `None` fails D3
    /// unless the run opts out ([`Options::partial`](super::Options::partial) or [`Options::skip`](super::Options::skip)).
    fn unreadable(&self) -> Option<&Self::Given>;

    /// How many writes the world behind the rule has seen so far (its bus counts them); a rule with no world: 0.
    fn writes(&self) -> usize;
}
