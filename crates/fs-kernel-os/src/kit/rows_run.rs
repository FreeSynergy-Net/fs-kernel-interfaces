//! The rows about running things: K4, K7, K8 and K9.
//!
//! Pattern: Conformance suite - one function per row.

use fs_kernel_catalogs::software::PackageName;
use fs_kernel_interfaces::object::Presence;

use crate::{
    Activity, ActivitySource, ElevatedRun, PackageFiles, PackageSystem, Privilege, Processes,
    SessionPerson, TrustedProgram,
};

/// Pattern: Test fixture (Template Method hooks) - what K4 is asked: a privilege that records, and one fixture run.
pub trait PrivilegeFixture {
    /// The privilege under test.
    fn privilege(&self) -> &dyn Privilege;
    /// The run to ask for.
    fn run(&self) -> ElevatedRun;
    /// The person refuses the next prompt.
    fn refuse_next_prompt(&self);
    /// How many prompts the person saw.
    fn prompts(&self) -> usize;
    /// How many runs happened.
    fn ran(&self) -> usize;
}

/// K4: two asks are two prompts; a refused prompt is a `Refusal` and nothing ran.
#[must_use]
pub fn check_privilege(fixture: &dyn PrivilegeFixture) -> Vec<&'static str> {
    let mut broken = Vec::new();
    let run = fixture.run();
    let _ = fixture.privilege().ask(&run);
    let _ = fixture.privilege().ask(&run);
    if fixture.prompts() != 2 {
        broken.push("K4 two asks are two prompts: nothing is cached");
    }
    let (prompts, ran) = (fixture.prompts(), fixture.ran());
    fixture.refuse_next_prompt();
    let answer = fixture.privilege().ask(&run);
    if answer.is_ok() || fixture.ran() != ran || fixture.prompts() != prompts + 1 {
        broken.push("K4 a refused prompt is a refusal and nothing ran");
    }
    broken
}

/// Pattern: Test fixture (Template Method hooks) - what K7 is asked.
pub trait ProcessesFixture {
    /// The processes under test.
    fn processes(&self) -> &dyn Processes;
    /// Processes whose list cannot be read.
    fn blind(&self) -> &dyn Processes;
    /// A proved program.
    fn program(&self) -> &TrustedProgram;
    /// The person of the session.
    fn person(&self) -> &SessionPerson;
    /// The identity the last start ran as.
    fn last_started_as(&self) -> Option<SessionPerson>;
}

/// K7: `start` runs as the session person; `running` is `Unknown` when the list cannot be read, which counts as yes.
#[must_use]
pub fn check_processes(fixture: &dyn ProcessesFixture) -> Vec<&'static str> {
    let mut broken = Vec::new();
    let started = fixture
        .processes()
        .start(fixture.program(), fixture.person());
    let as_person = started.is_ok_and(|s| s.person() == fixture.person());
    if !as_person || fixture.last_started_as().as_ref() != Some(fixture.person()) {
        broken.push("K7 a program starts as the session person");
    }
    let files = PackageFiles::default();
    let blind = fixture.blind().running(&files);
    if blind != crate::Running::Unknown || !blind.counts_as_yes() {
        broken.push("K7 an unreadable process list is unknown, and that counts as yes");
    }
    broken
}

/// K8: a package system answers absent, present with its version, or an error; "cannot ask" is never absent.
#[must_use]
pub fn check_package_system(
    system: &dyn PackageSystem,
    absent: &PackageName,
    installed: (&PackageName, &str),
    unaskable: &dyn PackageSystem,
) -> Vec<&'static str> {
    let mut broken = Vec::new();
    if system.state(absent) != Ok(Presence::Absent) {
        broken.push("K8 a name the system has nothing under is absent");
    }
    if system.state(installed.0) != Ok(Presence::present(installed.1)) {
        broken.push("K8 an installed name is present with exactly its version");
    }
    if unaskable.state(absent) == Ok(Presence::Absent) {
        broken.push("K8 a system that cannot be asked is never absent");
    }
    broken
}

/// K9: unavailable is an answer, never a guess.
#[must_use]
pub fn check_activity(
    active: &dyn ActivitySource,
    idle: &dyn ActivitySource,
    blind: &dyn ActivitySource,
) -> Vec<&'static str> {
    let mut broken = Vec::new();
    if active.now() != Activity::Active || idle.now() != Activity::Idle {
        broken.push("K9 a source says what it reads");
    }
    if !matches!(blind.now(), Activity::Unavailable(_)) {
        broken.push("K9 a source that cannot read says unavailable and never guesses");
    }
    broken
}
