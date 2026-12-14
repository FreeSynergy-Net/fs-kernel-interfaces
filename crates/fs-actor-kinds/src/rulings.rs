//! The questions every directory is asked.
//!
//! Pattern: Template Method - written as an extension trait with a blanket impl, so that no implementor can replace
//! the steps.

use fs_kernel_decision::{Answer, Reasons, Ruling};

use crate::{
    AbilityKey, ActorFacts, ActorFilter, ActorKindKey, KindChange, KindDirectory, Missing,
    ResolvedKind,
};

/// Pattern: Template Method - what is ruled about the kinds of a [`KindDirectory`], alike in every directory. Every
/// directory has these through the one impl below; none can supply its own, a security rule is not something an object
/// excuses itself from.
///
/// A directory cannot put its own change in the place of this one:
///
/// ```compile_fail,E0407
/// use fs_kernel_actor_kinds::*;
/// use fs_kernel_decision::{Reasons, Ruling};
///
/// struct Lax;
///
/// impl KindDirectory for Lax {
///     fn resolve(&self, _: &ActorKindKey) -> Option<&ResolvedKind> { None }
///     fn ability(&self, _: &AbilityKey) -> Option<&dyn Ability> { None }
///     fn graph(&self) -> KindGraph { KindGraph { nodes: Vec::new(), edges: Vec::new() } }
///     fn change(&self, _: &dyn ActorFacts, _: &ActorKindKey) -> Ruling<KindChange, Reasons<Missing>> {
///         Ruling::Nothing
///     }
/// }
/// ```
///
/// nor implement this trait itself:
///
/// ```compile_fail,E0119
/// use fs_kernel_actor_kinds::*;
///
/// struct Lax;
///
/// impl KindDirectory for Lax {
///     fn resolve(&self, _: &ActorKindKey) -> Option<&ResolvedKind> { None }
///     fn ability(&self, _: &AbilityKey) -> Option<&dyn Ability> { None }
///     fn graph(&self) -> KindGraph { KindGraph { nodes: Vec::new(), edges: Vec::new() } }
/// }
///
/// impl KindRulings for Lax {}
/// ```
pub trait KindRulings: KindDirectory {
    /// Whether actors of `kind` have `ability`; `Open` when the kind is unknown. Only `Yes` lets anything through.
    fn has(&self, kind: &ActorKindKey, ability: &AbilityKey) -> Answer {
        known(self, kind).map_or(Answer::Open, |found| found.has(ability))
    }

    /// Whether `kind` fits `filter`. An unknown kind fits none, not even the empty one: it is `Open`.
    fn matches(&self, kind: &ActorKindKey, filter: &ActorFilter) -> Answer {
        known(self, kind).map_or(Answer::Open, |found| filter.fits(found))
    }

    /// Whether `actor` may become a `to`. No when either kind is unknown, when they do not share one home module, when
    /// a fixed or unknown ability would be given or taken, or when a rule of the old kind about
    /// [`Step::leaving`](crate::Step::leaving) or of the new one about [`Step::entering`](crate::Step::entering) says
    /// no; the no keeps all of these. A yes carries the warnings and the states that end. Whether the sender may ask at
    /// all (people only) is the door's matter, not this one's.
    fn change(
        &self,
        actor: &dyn ActorFacts,
        to: &ActorKindKey,
    ) -> Ruling<KindChange, Reasons<Missing>> {
        crate::change::judge(self, actor, to)
    }
}

impl<D: KindDirectory + ?Sized> KindRulings for D {}

/// The kind `kind` of `directory`. One that is handed back under another key is not the one asked for: unknown.
pub(crate) fn known<'a, D: KindDirectory + ?Sized>(
    directory: &'a D,
    kind: &ActorKindKey,
) -> Option<&'a ResolvedKind> {
    directory.resolve(kind).filter(|found| found.key() == kind)
}
