//! What the gate is asked about one call.
//!
//! Pattern: Parameter Object - the facts of one call, bundled so the gate takes ONE object.

use fs_kernel_interfaces::module::ProgramName;

use crate::{CallId, ParticipantName, RiskClass, Sensitivity};

/// Pattern: Parameter Object - one call as the gate sees it: who acts, in which program, with which risk class (from the
/// marks, decided by the door, never by the caller), how sensitive the object is, and the id of the call.
///
/// The participant comes from a fact of the door, never from an argument of the call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallAsk {
    participant: ParticipantName,
    program: ProgramName,
    class: RiskClass,
    sensitivity: Sensitivity,
    call: CallId,
}

impl CallAsk {
    /// The facts of one call.
    #[must_use]
    pub fn new(
        participant: ParticipantName,
        program: ProgramName,
        class: RiskClass,
        sensitivity: Sensitivity,
        call: CallId,
    ) -> Self {
        Self {
            participant,
            program,
            class,
            sensitivity,
            call,
        }
    }

    /// The AI or bot that acts.
    #[must_use]
    pub fn participant(&self) -> &ParticipantName {
        &self.participant
    }

    /// The program the call goes to.
    #[must_use]
    pub fn program(&self) -> &ProgramName {
        &self.program
    }

    /// The risk class of the call.
    #[must_use]
    pub fn class(&self) -> RiskClass {
        self.class
    }

    /// What is known of the object the call touches.
    #[must_use]
    pub fn sensitivity(&self) -> Sensitivity {
        self.sensitivity
    }

    /// The id of the call (the question about it, if any, is stored under it).
    #[must_use]
    pub fn call(&self) -> &CallId {
        &self.call
    }
}
