//! The resolved graph behind one door.
//!
//! Pattern: Facade.

use fs_kernel_decision::{Answer, Ruling};

use crate::{
    Ability, AbilityKey, ActorFacts, ActorFilter, ActorKindKey, KindChange, KindGraph, Lacking,
    ResolvedKind,
};

/// Pattern: Facade over the resolved graph. A directory says what it knows ([`KindDirectory::resolve`],
/// [`KindDirectory::ability`] and [`KindDirectory::graph`]); the questions about a kind are answered by the kind and the
/// provided methods, alike in every directory. No directory overrides those: the conformance rows hold it to them.
pub trait KindDirectory: Send + Sync {
    /// The kind `kind`; `None` when it is unknown.
    fn resolve(&self, kind: &ActorKindKey) -> Option<&ResolvedKind>;

    /// The ability `ability`; `None` when it is unknown.
    fn ability(&self, ability: &AbilityKey) -> Option<&dyn Ability>;

    /// All kinds and who extends whom.
    fn graph(&self) -> KindGraph;

    /// Whether actors of `kind` have `ability`; `Open` when the kind is unknown. Only `Yes` lets anything through.
    fn has(&self, kind: &ActorKindKey, ability: &AbilityKey) -> Answer {
        self.resolve(kind)
            .map_or(Answer::Open, |known| known.has(ability))
    }

    /// Whether `kind` fits `filter`. An unknown kind fits none, not even the empty one: it is `Open`.
    fn matches(&self, kind: &ActorKindKey, filter: &ActorFilter) -> Answer {
        self.resolve(kind)
            .map_or(Answer::Open, |known| filter.fits(known))
    }

    /// Whether `actor` may become a `to`. No when either kind is unknown, when they do not share one home module, when
    /// a fixed or unknown ability would be given or taken, or when a rule of the old kind about
    /// [`Step::leaving`](crate::Step::leaving) or of the new one about [`Step::entering`](crate::Step::entering) says
    /// no; the no keeps all of these. A yes carries the warnings and the states that end. Whether the sender may ask at
    /// all (people only) is the door's matter, not this one's.
    fn change(&self, actor: &dyn ActorFacts, to: &ActorKindKey) -> Ruling<KindChange, Lacking> {
        crate::change::judge(self, actor, to)
    }
}
