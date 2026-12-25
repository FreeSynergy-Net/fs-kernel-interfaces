//! The pass: bound to a target, a revision and an actor.
//!
//! Pattern: Capability object - a value only the step can make, used once, by value.

use fs_kernel_types::Revision;

use super::{ActorId, OperatorRef, RefusalCode, Refused, Target};

/// Pattern: Capability object - the result of a step that passed: it names the target, the registry revision read and the
/// actor, and the step that acts takes it BY VALUE and checks it ([`check`](Self::check)). It is not `Clone`, not `Copy` and not
/// serializable, and valid for one call: a pass for one target, actor or revision never opens another.
///
/// SEALED CONSTRUCTOR (for the tool's sealed-constructor list): `Passed::new` is `pub(crate)` and called only from
/// `Evaluator::evaluate`.
#[derive(Debug, PartialEq, Eq)]
#[must_use = "a pass must be checked by the step that acts"]
pub struct Passed {
    target: Target,
    revision: Revision,
    actor: ActorId,
}

impl Passed {
    /// Only the step makes a pass.
    pub(crate) fn new(target: Target, revision: Revision, actor: ActorId) -> Self {
        Self {
            target,
            revision,
            actor,
        }
    }

    /// The revision this pass was given at.
    #[must_use]
    pub fn revision(&self) -> Revision {
        self.revision
    }

    /// The target this pass is for.
    #[must_use]
    pub fn target(&self) -> &Target {
        &self.target
    }

    /// The actor this pass is for.
    #[must_use]
    pub fn actor(&self) -> &ActorId {
        &self.actor
    }

    /// The acting step's check: the pass is consumed, and it holds only for the same target, the same actor and the same
    /// registry revision (a binding added or a revoke after the step moves the revision).
    ///
    /// # Errors
    /// [`Refused`] with `WrongTarget`, `WrongActor` or `Stale`.
    pub fn check(
        self,
        acts_on: &Target,
        now_revision: Revision,
        actor: &ActorId,
    ) -> Result<(), Refused> {
        let refuse = |code| Err(Refused::new(OperatorRef::door(), code));
        if &self.target != acts_on {
            return refuse(RefusalCode::WrongTarget);
        }
        if &self.actor != actor {
            return refuse(RefusalCode::WrongActor);
        }
        if self.revision != now_revision {
            return refuse(RefusalCode::Stale);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use fs_kernel_types::CheckedName;
    use fs_kernel_types::contract_name::{CommandKey, KindName};

    use super::*;
    use crate::ParticipantName;

    fn target(word: &str) -> Target {
        Target::capability(
            CommandKey::parse(word).expect("a key"),
            KindName::parse("Note").expect("a kind"),
        )
    }

    fn name(word: &str) -> ActorId {
        ActorId::seat(
            ParticipantName::parse(word).expect("a name"),
            crate::door::SeatKind::assumed(true),
        )
    }

    fn pass() -> Passed {
        Passed::new(target("note.update"), Revision::read(4), name("ada"))
    }

    #[test]
    fn a_pass_holds_for_its_own_target_actor_and_revision_only() {
        assert_eq!(
            pass().check(&target("note.update"), Revision::read(4), &name("ada")),
            Ok(())
        );
        let code = |r: Result<(), Refused>| r.expect_err("refused").refusal_code();
        assert_eq!(
            code(pass().check(&target("note.delete"), Revision::read(4), &name("ada"))),
            RefusalCode::WrongTarget
        );
        assert_eq!(
            code(pass().check(&target("note.update"), Revision::read(4), &name("bob"))),
            RefusalCode::WrongActor
        );
        assert_eq!(
            code(pass().check(&target("note.update"), Revision::read(5), &name("ada"))),
            RefusalCode::Stale
        );
        assert_eq!(
            code(pass().check(&target("note.update"), Revision::read(3), &name("ada"))),
            RefusalCode::Stale
        );
    }
}
