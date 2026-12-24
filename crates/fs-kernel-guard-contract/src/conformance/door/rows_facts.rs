//! Row 21: facts written by a module, not by the door.
//!
//! Pattern: Template Method (a fixed list of checks, each one ensured on the report).
//!
//! WHAT THIS ROW CAN SHOW and what it cannot: the contract has no way to tell the door's facts from a module's (an
//! [`ActorFacts`] is a plain trait anybody may implement), and it does not invent one. What holds, and is checked here, is that the
//! [`Passed`](crate::door::Passed) an evaluation gives names the actor the facts CLAIMED, the target and the registry revision, and
//! that the acting step refuses it for any other actor, target or revision. That the acting step takes the actor from the DOOR's seat
//! fact and never from module facts is the door crate's duty (the audit of `ActorId::person`), not provable here.

use fs_kernel_decision::Answer;
use fs_kernel_types::Revision;

use crate::door::{
    ActorFacts, ActorId, BindingLevel, FactsFailure, Passed, PositiveRef, RefusalCode, Refused,
};

use super::drive::{Checks, Drive};
use super::fakes::FakeRegistry;
use super::helpers::{bound, human, name, object_target, step_for, target};

/// Facts as a module would write them: a plain implementation that claims an actor and says yes to everything.
struct ModuleFacts(ActorId);

impl ActorFacts for ModuleFacts {
    fn actor(&self) -> &ActorId {
        &self.0
    }

    fn holds(&self, _: Revision, _: &PositiveRef) -> Result<Answer, FactsFailure> {
        Ok(Answer::Yes)
    }
}

/// A fresh pass for the claimed actor of module facts.
fn pass(drive: &dyn Drive, registry: &FakeRegistry, claimed: &ActorId) -> Option<Passed> {
    drive
        .run(
            &step_for(vec![claimed.clone()]),
            registry,
            &ModuleFacts(claimed.clone()),
            &registry.mark(),
            &target(),
        )
        .ok()
}

fn code(got: Result<(), Refused>) -> Option<RefusalCode> {
    got.err().map(|r| r.refusal_code())
}

/// Row 21.
pub fn run(report: &mut Checks, drive: &dyn Drive) {
    let (claimed, real) = (name("claimed"), name("real"));
    let registry = FakeRegistry::at(5, vec![bound("g", BindingLevel::Kind, human())]);
    let revision = registry.revision_now();
    let Some(first) = pass(drive, &registry, &claimed) else {
        report.fail("door 21: module facts that say yes give a pass", None);
        return;
    };
    report.ensure(
        first.actor() == &claimed && first.target() == &target(),
        "door 21: the pass names the actor the facts claimed and the target",
    );
    report.ensure(
        pass(drive, &registry, &claimed).map(|p| code(p.check(&target(), revision, &real)))
            == Some(Some(RefusalCode::WrongActor)),
        "door 21: the acting step that knows another (the real) actor refuses the pass",
    );
    report.ensure(
        pass(drive, &registry, &claimed)
            .map(|p| code(p.check(&object_target(1), revision, &claimed)))
            == Some(Some(RefusalCode::WrongTarget)),
        "door 21: the pass does not open another target",
    );
    let moved = Revision::read(revision.number() + 1);
    report.ensure(
        pass(drive, &registry, &claimed).map(|p| code(p.check(&target(), moved, &claimed)))
            == Some(Some(RefusalCode::Stale)),
        "door 21: the pass is stale once the registry revision moved",
    );
    report.ensure(
        first.check(&target(), revision, &claimed).is_ok(),
        "door 21: used once, by value, for what it names, the pass holds (the door must give the actor from ITS seat fact)",
    );
}
