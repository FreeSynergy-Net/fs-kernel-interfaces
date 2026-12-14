//! One policy never looser than another.
//!
//! Pattern: Specification (policy containment) - a chosen policy is accepted only if it grants nothing a source denies and
//! drops no duty a source requires.

use fs_kernel_decision::{Pending, Ruling};

use crate::{Excess, Loosening, Permission, Policy};

impl Policy {
    /// Whether this policy (an export's) is never looser than `source`: yes; no, with where it is looser; or not-yet when
    /// two constraints cannot be compared. Overrides are no part of a policy, so they cannot reach this path.
    pub fn no_looser_than(&self, source: &Self) -> Ruling<(), Excess> {
        let mut waiting: Option<Pending> = None;
        for mine in self.permissions() {
            match within_some(mine, source) {
                Ruling::No(excess) => return Ruling::No(excess),
                Ruling::NotYet(pending) => waiting = Some(join(waiting, pending)),
                Ruling::Yes(()) | Ruling::Nothing => {}
            }
        }
        for banned in source.prohibitions() {
            let grants = self
                .permissions()
                .iter()
                .any(|p| p.rule().action() == banned.action());
            if !grants {
                continue;
            }
            if banned.constraints().is_empty() {
                return Ruling::No(Excess::on(banned.action().clone(), Loosening::Grants));
            }
            // A prohibition under constraints: whether the permission stays clear of it is not comparable.
            waiting = Some(join(waiting, incomparable()));
        }
        waiting.map_or(Ruling::Yes(()), Ruling::NotYet)
    }
}

fn join(before: Option<Pending>, pending: Pending) -> Pending {
    match before {
        Some(before) => before.and(pending),
        None => pending,
    }
}

fn incomparable() -> Pending {
    use fs_kernel_decision::{NeedKey, Needed};
    Pending::missing(Needed::of(NeedKey::fixed("constraint.comparable")))
}

/// `mine` against the permissions of `source` for the same action: yes if one of them contains it.
fn within_some(mine: &Permission, source: &Policy) -> Ruling<(), Excess> {
    let action = mine.rule().action();
    let theirs: Vec<&Permission> = source
        .permissions()
        .iter()
        .filter(|p| p.rule().action() == action)
        .collect();
    if theirs.is_empty() {
        return Ruling::No(Excess::on(action.clone(), Loosening::Grants));
    }
    // `Policy::grants` unions the duties of every permission that applies, so an export keeps the duties of ALL of them.
    for duty in theirs.iter().flat_map(|p| p.duties()) {
        if !mine.duties().contains(duty) {
            return Ruling::No(Excess::on(
                action.clone(),
                Loosening::DropsDuty(duty.clone()),
            ));
        }
    }
    let mut waiting: Option<Pending> = None;
    let mut first_no: Option<Excess> = None;
    for one in theirs {
        match within(mine, one) {
            Ruling::Yes(()) => return Ruling::Yes(()),
            Ruling::NotYet(pending) => waiting = Some(join(waiting, pending)),
            Ruling::No(excess) => {
                first_no.get_or_insert(excess);
            }
            Ruling::Nothing => {}
        }
    }
    match (waiting, first_no) {
        (Some(pending), _) => Ruling::NotYet(pending),
        (None, Some(excess)) => Ruling::No(excess),
        (None, None) => Ruling::Nothing,
    }
}

/// `mine` contained in `theirs` (same action): every constraint of `theirs` is matched by a no wider one of `mine`, and
/// every duty of `theirs` is kept.
fn within(mine: &Permission, theirs: &Permission) -> Ruling<(), Excess> {
    let action = mine.rule().action();
    for duty in theirs.duties() {
        if !mine.duties().contains(duty) {
            return Ruling::No(Excess::on(
                action.clone(),
                Loosening::DropsDuty(duty.clone()),
            ));
        }
    }
    let mut waiting: Option<Pending> = None;
    for bound in theirs.rule().constraints() {
        let same: Vec<_> = mine
            .rule()
            .constraints()
            .iter()
            .filter(|c| c.operand() == bound.operand())
            .collect();
        if same.is_empty() && !mine.rule().constraints().is_empty() {
            // Constraints of another kind only (a purpose where the source has a date): not comparable.
            waiting = Some(join(waiting, incomparable()));
            continue;
        }
        if same.is_empty() {
            let how = Loosening::Loosens(bound.operand().clone());
            return Ruling::No(Excess::on(action.clone(), how));
        }
        let mut answers = same.iter().map(|c| c.within(bound.as_ref()));
        if answers.any(|a| matches!(a, Ruling::Yes(()))) {
            continue;
        }
        let pending = same.iter().find_map(|c| match c.within(bound.as_ref()) {
            Ruling::NotYet(pending) => Some(pending),
            _ => None,
        });
        if let Some(pending) = pending {
            waiting = Some(join(waiting, pending));
        } else {
            let how = Loosening::Loosens(bound.operand().clone());
            return Ruling::No(Excess::on(action.clone(), how));
        }
    }
    waiting.map_or(Ruling::Yes(()), Ruling::NotYet)
}
