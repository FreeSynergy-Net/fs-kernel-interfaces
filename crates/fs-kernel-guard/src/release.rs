//! One release: what a person let an AI do, without asking again.
//!
//! Pattern: Value Object with a security floor in its constructor.

use fs_kernel_interfaces::module::ProgramName;

use crate::{ParticipantName, RiskClass};

/// A class that can never be released was named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotReleasable(pub RiskClass);

/// Pattern: Value Object - a participant may do calls of ONE risk class in ONE program without being asked each time
/// (was `AiGrant`). The constructor is the floor: a class that [`asks always`](RiskClass::asks_always) and the excluded
/// class cannot be released, so no stored release can ever lift them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    participant: ParticipantName,
    class: RiskClass,
    program: ProgramName,
}

impl Release {
    /// A release.
    ///
    /// # Errors
    /// [`NotReleasable`] for a class that is not [`releasable`](RiskClass::releasable).
    pub fn new(
        participant: ParticipantName,
        class: RiskClass,
        program: ProgramName,
    ) -> Result<Self, NotReleasable> {
        if class.releasable() {
            Ok(Self {
                participant,
                class,
                program,
            })
        } else {
            Err(NotReleasable(class))
        }
    }

    /// Who was released.
    #[must_use]
    pub fn participant(&self) -> &ParticipantName {
        &self.participant
    }

    /// The risk class released.
    #[must_use]
    pub fn class(&self) -> RiskClass {
        self.class
    }

    /// The program it holds in.
    #[must_use]
    pub fn program(&self) -> &ProgramName {
        &self.program
    }
}
