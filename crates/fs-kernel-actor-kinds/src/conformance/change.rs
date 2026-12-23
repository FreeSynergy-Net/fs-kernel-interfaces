//! Rows of a change of kind.
//!
//! Pattern: Template Method.

use std::collections::BTreeSet;

use fs_kernel_decision::{Answer, ReasonCode, Reasons, Ruling};

use super::{Fault, Rows};
use crate::rulings::known;
use crate::{
    Ability, AbilityKey, ActorFacts, ActorKindKey, Binding, KindDirectory, KindRuling, KindRulings,
    Missing, Step,
};

/// Rows of [`KindRulings::change`](crate::KindRulings::change) for `actor` becoming `to`: `change-unknown` (an unknown kind is a no),
/// `change-home` (kinds without one shared home are a no), `fixed-kept` (a fixed or unknown ability that would be given
/// or taken is a no that names it), `change-collects` (a no keeps all that the leave and enter rules lack),
/// `change-yes` (a yes only when nothing above refuses and every rule says yes), `change-ends` (a yes lists exactly the
/// states whose track the new kind lacks).
#[must_use]
pub fn check_change(
    directory: &dyn KindDirectory,
    actor: &dyn ActorFacts,
    to: &ActorKindKey,
) -> Vec<Fault> {
    let mut rows = Rows::default();
    let from = actor.kind();
    let whole = directory.change(actor, to);
    let lacking: Option<&Reasons<Missing>> = match &whole {
        Ruling::No(lacking) => Some(lacking),
        _ => None,
    };
    let names = |code: ReasonCode, kind: Option<&ActorKindKey>, ability: Option<&AbilityKey>| {
        lacking.is_some_and(|all| {
            all.iter()
                .any(|m| *m.code() == code && m.kind() == kind && m.ability() == ability)
        })
    };
    let (old, new) = (known(directory, from), known(directory, to));
    let mut refused = false;
    for (key, found) in [(from, old), (to, new)] {
        if found.is_none() {
            refused = true;
            rows.check(
                names(Missing::KIND_UNKNOWN, Some(key), None),
                "change-unknown",
                key,
            );
        }
    }
    if let (Some(old), Some(new)) = (old, new) {
        if old.home().is_none() || old.home() != new.home() {
            refused = true;
            rows.check(
                names(Missing::OTHER_HOME, Some(to), None),
                "change-home",
                to,
            );
        }
        let abilities: BTreeSet<&AbilityKey> = old.granted().chain(new.granted()).collect();
        for ability in abilities {
            if old.has(ability) == new.has(ability) {
                continue;
            }
            let code = match directory.ability(ability).map(Ability::binding) {
                None => Missing::ABILITY_UNKNOWN,
                Some(Binding::Fixed) => Missing::FIXED_ABILITY,
                Some(Binding::Changeable) => continue,
            };
            refused = true;
            rows.check(names(code, None, Some(ability)), "fixed-kept", ability);
        }
    }
    let single: Vec<KindRuling> = [
        (old, Step::leaving(from.clone())),
        (new, Step::entering(to.clone())),
    ]
    .into_iter()
    .filter_map(|(kind, step)| kind.map(|kind| kind.try_step(actor, &step)))
    .collect();
    for one in &single {
        if let Ruling::No(own) = one {
            refused = true;
            rows.check(
                own.iter()
                    .all(|m| lacking.is_some_and(|all| all.iter().any(|a| a == m))),
                "change-collects",
                to,
            );
        }
    }
    if let Ruling::Yes(change) = &whole {
        rows.check(
            !refused && single.iter().all(|one| matches!(one, Ruling::Yes(_))),
            "change-yes",
            to,
        );
        let ending = actor
            .states()
            .iter()
            .filter(|held| new.is_none_or(|kind| kind.holds_track(held.track()) != Answer::Yes));
        rows.check(change.ending().iter().eq(ending), "change-ends", to);
    }
    rows.0
}
