//! The fake processes.
//!
//! Pattern: Test double (recording) - records the identity a program is started as; its process list can be unreadable.

use std::sync::Mutex;

use crate::OsRefusal;
use fs_kernel_types::contract_name::CheckedName;

use super::ProcessesFixture;
use crate::{
    Ended, PackageFiles, ProcessId, Processes, Running, SessionPerson, Started, TrustedProgram,
};

/// Pattern: Test double (recording) - a [`Processes`] with a process list that can be unreadable.
// each flag is one switch of a test double (a mutant the rows must catch), not a state
#[allow(clippy::struct_excessive_bools)]
pub struct FakeProcesses {
    started_as: Mutex<Vec<SessionPerson>>,
    readable: bool,
    as_root: bool,
    guesses_no: bool,
    starts_system_tools: bool,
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
            starts_system_tools: false,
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

    /// The MUTANT the row K18 must catch: it starts a tool of the system as a person's program.
    #[must_use]
    pub fn starting_system_tools(mut self) -> Self {
        self.starts_system_tools = true;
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
    fn start(&self, program: &TrustedProgram, who: &SessionPerson) -> Result<Started, OsRefusal> {
        if program.origin() == crate::ProgramOrigin::SystemTool && !self.starts_system_tools {
            return Err(OsRefusal::forbidden(
                "a tool of the system is never a person's program",
            ));
        }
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

    fn stop(&self, _started: &Started) -> Result<Ended, OsRefusal> {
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
    /// A tool of the system (proved by `Places::system_tool`).
    pub system_tool: TrustedProgram,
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

    fn system_tool(&self) -> &TrustedProgram {
        &self.system_tool
    }

    fn last_started_as(&self) -> Option<SessionPerson> {
        self.good.last_started_as()
    }
}
