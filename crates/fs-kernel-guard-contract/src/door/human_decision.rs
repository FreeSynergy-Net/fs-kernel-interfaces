//! The proof that a person decided.
//!
//! Pattern: Capability object - a value only the door can make, used by reference to call the mark writer.

use super::{ActorFacts, OperatorRef, PersonActor, PositiveRef, RefusalCode, Refused};
use super::{ActorId, Passed};
use fs_kernel_interfaces::module::Context;

/// Pattern: Capability object - the decision of a person, in person at the seat. It is the only thing that lets a [`MarkWriter`](super::MarkWriter)
/// be called, so a run, a job, an AI seat or a module cannot even form the call. SEALED CONSTRUCTOR (for the tool's sealed-constructor
/// list): `HumanDecision::new` is `pub(crate)` and called only from [`Passed::into_human_decision`]. It is not `Clone`, not `Copy`
/// and not serializable, so it cannot be stored, sent or kept for later.
///
/// No caller can build one:
///
/// ```compile_fail
/// use fs_kernel_guard_contract::door::HumanDecision;
/// let _ = HumanDecision::new;
/// ```
///
/// ```compile_fail
/// use fs_kernel_guard_contract::door::HumanDecision;
/// fn forge() -> HumanDecision {
///     HumanDecision { by: todo!() }
/// }
/// ```
///
/// ```compile_fail
/// use fs_kernel_guard_contract::door::HumanDecision;
/// fn copy(decision: &HumanDecision) -> HumanDecision {
///     decision.clone()
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
#[must_use = "a decision is only made to be handed to the mark writer"]
pub struct HumanDecision {
    by: PersonActor,
}

impl HumanDecision {
    /// Only the door makes a decision.
    pub(crate) fn new(by: PersonActor) -> Self {
        Self { by }
    }

    /// The person who decided.
    #[must_use]
    pub fn by(&self) -> &PersonActor {
        &self.by
    }
}

impl Passed {
    /// The step that changes the guards asks the door for the decision of the person: the pass is consumed, its actor must be a
    /// PERSON (never a seat), the facts must say that this actor is a human at the revision of the pass, and the connection
    /// `context` (the one the door holds for this call, never one from an argument of the caller) must say [`Context::in_person`]
    /// for that same person: no AI on the person's seat, no run, no module, no other initiator.
    ///
    /// # Errors
    /// [`Refused`]: `WrongActor` (a seat, not a human, not in person, or another person than the pass names) or `GuardFailed` (the
    /// fact could not be read).
    pub fn into_human_decision(
        self,
        facts: &dyn ActorFacts,
        context: &Context,
    ) -> Result<HumanDecision, Refused> {
        let refuse = |code| Refused::new(OperatorRef::door(), code);
        let ActorId::Person(person) = self.actor() else {
            return Err(refuse(RefusalCode::WrongActor));
        };
        let who = person.clone();
        if !context.in_person() || context.person().id != who.person_ref().id {
            return Err(refuse(RefusalCode::WrongActor));
        }
        if facts.actor() != self.actor() {
            return Err(refuse(RefusalCode::WrongActor));
        }
        match facts.holds(self.revision(), &PositiveRef::Human) {
            Ok(fs_kernel_decision::Answer::Yes) => Ok(HumanDecision::new(who)),
            Ok(_) => Err(refuse(RefusalCode::WrongActor)),
            Err(_) => Err(refuse(RefusalCode::GuardFailed)),
        }
    }
}
