//! The fake processes.
//!
//! Pattern: Test double (recording) - records the identity a program is started as; its process list can be unreadable.

use std::sync::Mutex;

use fs_kernel_interfaces::module::Refusal;
use fs_kernel_types::contract_name::CheckedName;

use super::ProcessesFixture;
use crate::{
    Ended, PackageFiles, ProcessId, Processes, Running, SessionPerson, Started, TrustedProgram,
};

/// Pattern: Test double (recording) - a [`Processes`] with a process list that can be unreadable.
pub struct FakeProcesses {
    started_as: Mutex<Vec<SessionPerson>>,
    readable: bool,
    as_root: bool,
    guesses_no: bool,
}

impl FakeProcesses {
    /// A fake whose list is readable and which starts as the asked person.
    #[must_use]
    pub fn readable() -> Self {
        Self {
            started_as: Mutex::new(Vec::new()),
            readable: true,
            as_root: false,
            guesses_no: false,
        }
    }

    /// A fake whose process list cannot be read.
    #[must_use]
    pub fn blind() -> Self {
        Self {
            readable: false,
            ..Self::readable()
        }
    }

    /// The MUTANT the row K7 must catch: it starts every program as `root`.
    #[must_use]
    pub fn starting_as_root(mut self) -> Self {
        self.as_root = true;
        self
    }

    /// The MUTANT the row K7 must catch: an unreadable list is answered `No`.
    #[must_use]
    pub fn guessing_no_when_blind(mut self) -> Self {
        self.guesses_no = true;
        self
    }

    /// The identity of the last start.
    ///
    /// # Panics
    /// The record of the fake was poisoned by a panic.
    #[must_use]
    pub fn last_started_as(&self) -> Option<SessionPerson> {
        self.started_as
            .lock()
            .expect("the fake record")
            .last()
            .cloned()
    }
}

impl Processes for FakeProcesses {
    fn start(&self, _program: &TrustedProgram, who: &SessionPerson) -> Result<Started, Refusal> {
        let identity = if self.as_root {
            SessionPerson::parse("root").expect("root is a valid name")
        } else {
            who.clone()
        };
        self.started_as
            .lock()
            .expect("the fake record")
            .push(identity.clone());
        Ok(Started::new(ProcessId(4242), identity))
    }

    fn running(&self, _files: &PackageFiles) -> Running {
        if self.readable || self.guesses_no {
            Running::No
        } else {
            Running::Unknown
        }
    }

    fn stop(&self, _started: &Started) -> Result<Ended, Refusal> {
        Ok(Ended::Succeeded)
    }
}

/// Pattern: Test double - the fixture of the row K7: a good fake, a blind one, a program and a person.
pub struct ProcessesCase {
    /// The processes under test.
    pub good: FakeProcesses,
    /// Processes whose list cannot be read.
    pub blind: FakeProcesses,
    /// A proved program.
    pub program: TrustedProgram,
    /// The person of the session.
    pub person: SessionPerson,
}

impl ProcessesFixture for ProcessesCase {
    fn processes(&self) -> &dyn Processes {
        &self.good
    }

    fn blind(&self) -> &dyn Processes {
        &self.blind
    }

    fn program(&self) -> &TrustedProgram {
        &self.program
    }

    fn person(&self) -> &SessionPerson {
        &self.person
    }

    fn last_started_as(&self) -> Option<SessionPerson> {
        self.good.last_started_as()
    }
}
