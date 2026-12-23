//! A change of the kind of one actor.
//!
//! Pattern: Template Method - the checks every change has stand here once; the kinds add their own rules.

use std::collections::BTreeSet;

use fs_kernel_decision::{Answer, Reasons, Ruling};

use crate::ruling::collected;
use crate::rulings::known;
use crate::{
    Ability, AbilityKey, ActorFacts, ActorKindKey, Binding, KindDirectory, KindRuling, Missing,
    ResolvedKind, StateHeld, Step, Warnings,
};

/// Pattern: Result Object - what a change of kind that may happen brings with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindChange {
    warnings: Warnings,
    ending: Vec<StateHeld>,
}

impl KindChange {
    /// What the rules of both kinds say follows.
    #[must_use]
    pub fn warnings(&self) -> &Warnings {
        &self.warnings
    }

    /// The states that end with the change: the new kind has no such track.
    #[must_use]
    pub fn ending(&self) -> &[StateHeld] {
        &self.ending
    }
}

/// Behind [`KindRulings::change`](crate::KindRulings::change). Everything is asked and every no is kept.
pub(crate) fn judge<D: KindDirectory + ?Sized>(
    directory: &D,
    actor: &dyn ActorFacts,
    to: &ActorKindKey,
) -> Ruling<KindChange, Reasons<Missing>> {
    let from = actor.kind();
    let (old, new) = (known(directory, from), known(directory, to));
    let mut lacking = Vec::new();
    for (key, found) in [(from, old), (to, new)] {
        if found.is_none() {
            lacking.push(Missing::named(Missing::KIND_UNKNOWN).about_kind(key.clone()));
        }
    }
    let mut ending = Vec::new();
    if let (Some(old), Some(new)) = (old, new) {
        if old.home().is_none() || old.home() != new.home() {
            lacking.push(Missing::named(Missing::OTHER_HOME).about_kind(to.clone()));
        }
        lacking.extend(altered(directory, old, new));
        ending = actor
            .states()
            .iter()
            .filter(|held| new.holds_track(held.track()) != Answer::Yes)
            .cloned()
            .collect();
    }
    let leave = old.map(|kind| kind.try_step(actor, &Step::leaving(from.clone())));
    let enter = new.map(|kind| kind.try_step(actor, &Step::entering(to.clone())));
    lacking
        .into_iter()
        .map(|missing| KindRuling::No(Reasons::one(missing)))
        .chain(leave)
        .chain(enter)
        .fold(KindRuling::Yes(Warnings::default()), collected)
        .map_yes(|warnings| KindChange { warnings, ending })
}

/// The abilities the change would alter although it must not: the fixed ones, and those nobody knows.
fn altered<D: KindDirectory + ?Sized>(
    directory: &D,
    old: &ResolvedKind,
    new: &ResolvedKind,
) -> Vec<Missing> {
    let named: BTreeSet<&AbilityKey> = old.granted().chain(new.granted()).collect();
    named
        .into_iter()
        .filter(|ability| old.has(ability) != new.has(ability))
        .filter_map(|ability| {
            let code = match directory.ability(ability).map(Ability::binding) {
                None => Missing::ABILITY_UNKNOWN,
                Some(Binding::Fixed) => Missing::FIXED_ABILITY,
                Some(Binding::Changeable) => return None,
            };
            Some(Missing::named(code).about_ability(ability.clone()))
        })
        .collect()
}
