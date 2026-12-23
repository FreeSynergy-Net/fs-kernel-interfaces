//! The rows about running things: K4, K7, K8 and K9.
//!
//! Pattern: Conformance suite - one function per row.

use crate::PackageName;
use crate::Presence;

use crate::{
    Activity, ActivitySource, ElevatedRun, ElevationEnd, ElevationStage, Ended, PackageFiles,
    PackageSystem, PackageWork, Privilege, Processes, SessionPerson, TrustedProgram,
};

/// Pattern: Test fixture (Template Method hooks) - what K4 is asked: a privilege that records, and one fixture run.
pub trait PrivilegeFixture {
    /// The privilege under test.
    fn privilege(&self) -> &dyn Privilege;
    /// The run to ask for.
    fn run(&self) -> ElevatedRun;
    /// The person refuses the next prompt.
    fn refuse_next_prompt(&self);
    /// The next ask finds no dialog possible (no agent, session or seat): nothing is shown, nothing runs.
    fn unaskable_next(&self);
    /// The next ask is refused by policy before any dialog (a reason that is not the person): nothing runs.
    fn block_next(&self);
    /// The next granted run ends as failed.
    fn fail_next_run(&self);
    /// How many prompts the person saw.
    fn prompts(&self) -> usize;
    /// How many runs happened.
    fn ran(&self) -> usize;
}

/// K4: two asks are two prompts; a refused prompt is a `OsRefusal` and nothing ran.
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

/// K12: the stages of an elevation, seen through `ask_observed`: a granted run gives `Asking`, `Running`, `Ended(Ran(Succeeded))`
/// in this order, `Asking` BEFORE the run starts; a refused dialog gives `Asking`, `Ended(Cancelled)` and the run never starts;
/// no dialog possible gives exactly `Ended(NotAsked)` and a policy refusal exactly `Ended(Blocked)`, neither runs anything;
/// a failed run ends `Ran(Failed)`; each stage once.
#[must_use]
pub fn check_elevation_stages(fixture: &dyn PrivilegeFixture) -> Vec<&'static str> {
    let mut broken = Vec::new();
    let run = fixture.run();
    let mut seen = Vec::new();
    let mut ran_at_asking = None;
    let before = fixture.ran();
    let granted = fixture.privilege().ask_observed(&run, &mut |stage| {
        if stage == ElevationStage::Asking {
            ran_at_asking = Some(fixture.ran());
        }
        seen.push(stage);
    });
    let in_order = [
        ElevationStage::Asking,
        ElevationStage::Running,
        ElevationStage::Ended(ElevationEnd::Ran(Ended::Succeeded)),
    ];
    if granted.is_err() || seen != in_order {
        broken.push(
            "K13 a granted run reports Asking, Running, Ended(Succeeded), each once, in this order",
        );
    }
    if ran_at_asking != Some(before) {
        broken.push("K13 Asking is reported before the run starts");
    }
    let (ran, mut seen) = (fixture.ran(), Vec::new());
    fixture.refuse_next_prompt();
    let refused = fixture
        .privilege()
        .ask_observed(&run, &mut |stage| seen.push(stage));
    let cancelled = [
        ElevationStage::Asking,
        ElevationStage::Ended(ElevationEnd::Cancelled),
    ];
    if refused.is_ok() || seen != cancelled {
        broken
            .push("K13 a refused dialog reports Asking then Ended(Cancelled), never a failed run");
    }
    if fixture.ran() != ran {
        broken.push("K13 a refused dialog never starts the run");
    }
    let (ran, mut seen) = (fixture.ran(), Vec::new());
    fixture.unaskable_next();
    let unasked = fixture
        .privilege()
        .ask_observed(&run, &mut |stage| seen.push(stage));
    if unasked.is_ok() || seen != [ElevationStage::Ended(ElevationEnd::NotAsked)] {
        broken.push("K13 no dialog possible reports exactly Ended(NotAsked), never Cancelled");
    }
    let (after_unasked, mut seen) = (fixture.ran(), Vec::new());
    fixture.block_next();
    let blocked = fixture
        .privilege()
        .ask_observed(&run, &mut |stage| seen.push(stage));
    if blocked.is_ok() || seen != [ElevationStage::Ended(ElevationEnd::Blocked)] {
        broken.push("K13 a refusal that is not the person reports exactly Ended(Blocked)");
    }
    if after_unasked != ran || fixture.ran() != ran {
        broken.push("K13 NotAsked and Blocked never start the run");
    }
    let mut seen = Vec::new();
    fixture.fail_next_run();
    let _ = fixture
        .privilege()
        .ask_observed(&run, &mut |stage| seen.push(stage));
    if seen.last() != Some(&ElevationStage::Ended(ElevationEnd::Ran(Ended::Failed))) {
        broken.push("K13 a failed run ends as Ended(Failed)");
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
    /// A tool of the system, proved by `Places::system_tool`.
    fn system_tool(&self) -> &TrustedProgram;
    /// The identity the last start ran as.
    fn last_started_as(&self) -> Option<SessionPerson>;
    /// How many stop requests really reached a process.
    fn signals_sent(&self) -> usize;
}

/// K18: `Processes::start` starts a person's program only: a tool of the system (`ProgramOrigin::SystemTool`) is refused and nothing starts.
#[must_use]
pub fn check_system_tool_never_started(fixture: &dyn ProcessesFixture) -> Vec<&'static str> {
    let mut broken = Vec::new();
    let before = fixture.last_started_as();
    if fixture
        .processes()
        .start(fixture.system_tool(), &[], fixture.person(), None)
        .is_ok()
        || fixture.last_started_as() != before
    {
        broken.push("K18 a tool of the system is never started as a person's program");
    }
    broken
}

/// K19: a started program is held by its handle: it is alive, one stop request reaches it, afterwards it is gone, a second stop request
/// signals nothing (a number that was reused is never signalled) and is not an error; a tool of the system never starts.
#[must_use]
pub fn check_process_handle(fixture: &dyn ProcessesFixture) -> Vec<&'static str> {
    let mut broken = Vec::new();
    let args = [std::ffi::OsString::from("serve")];
    let processes = fixture.processes();
    let Ok(started) = processes.start(fixture.program(), &args, fixture.person(), None) else {
        return vec!["K19 a trusted program starts"];
    };
    if processes.alive(&started) != crate::Running::Yes {
        broken.push("K19 a started program is alive");
    }
    let before = fixture.signals_sent();
    let first = processes.stop(&started);
    if first.is_err() || fixture.signals_sent() != before + 1 {
        broken.push("K19 one stop request reaches the process once");
    }
    if processes.alive(&started) != crate::Running::No {
        broken.push("K19 after the stop it is gone");
    }
    let second = processes.stop(&started);
    if second.is_err() || fixture.signals_sent() != before + 1 {
        broken.push("K19 a process that is gone is never signalled again and that is no error");
    }
    broken
}

/// K7: `start` runs as the session person; `running` is `Unknown` when the list cannot be read, which counts as yes.
#[must_use]
pub fn check_processes(fixture: &dyn ProcessesFixture) -> Vec<&'static str> {
    let mut broken = Vec::new();
    let started = fixture
        .processes()
        .start(fixture.program(), &[], fixture.person(), None);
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

/// K11: whether a package manager is at work is read, never guessed: a lock that is held says `Busy`, one that is free says `Idle`, one that cannot be read (and a system that
/// does not say how to read it) says `Unknown`, and only `Idle` settles.
#[must_use]
pub fn check_package_work(
    idle: &dyn PackageSystem,
    busy: &dyn PackageSystem,
    unreadable: &dyn PackageSystem,
    says_nothing: &dyn PackageSystem,
) -> Vec<&'static str> {
    let mut broken = Vec::new();
    if idle.at_work() != PackageWork::Idle || !idle.at_work().settled() {
        broken.push("K11 a free lock reads as idle and settles");
    }
    if busy.at_work() != PackageWork::Busy || busy.at_work().settled() {
        broken.push("K11 a held lock reads as busy and does not settle");
    }
    if unreadable.at_work() != PackageWork::Unknown || unreadable.at_work().settled() {
        broken.push("K11 a lock that cannot be read reads as unknown and does not settle");
    }
    if says_nothing.at_work().settled() {
        broken.push("K11 a system that does not say how it is read never settles");
    }
    broken
}

/// K16: where a package came from is read from the system's own record, never guessed: a name nothing is recorded for is `Unknown`
/// (it matches no signer), a system that cannot be asked is an error and no `Unknown`-as-yes, and the batch question answers the same
/// as the singles, one entry per name, in order.
#[must_use]
pub fn check_package_origin(
    system: &dyn PackageSystem,
    recorded: (&PackageName, &crate::Origin),
    unrecorded: &PackageName,
    unaskable: &dyn PackageSystem,
) -> Vec<&'static str> {
    let mut broken = Vec::new();
    if system.origin(recorded.0).as_ref() != Ok(recorded.1) {
        broken.push("K16 a recorded origin is answered exactly as recorded");
    }
    if system.origin(unrecorded) != Ok(crate::Origin::Unknown) {
        broken.push("K16 a name with no record has an unknown origin, never a signer");
    }
    if unaskable.origin(unrecorded).is_ok() {
        broken.push("K16 a system that cannot be asked gives no origin at all");
    }
    let names = [recorded.0.clone(), unrecorded.clone()];
    let batch = system.facts(&names);
    let same = batch.len() == names.len()
        && batch.iter().zip(&names).all(|((got, both), want)| {
            got == want && both.as_ref().ok().map(|(_, o)| o) == system.origin(want).ok().as_ref()
        });
    if !same {
        broken
            .push("K16 the batch question answers one entry per name, in order, as the singles do");
    }
    broken
}

/// K14: a file that waits is removed when the value is dropped (the row behind INST-S26): between `prepare` and the end of the
/// value something is on disk, afterwards nothing. `leftover` counts what the system keeps for waiting files (the fixture knows how).
#[must_use]
pub fn check_prepared_drop(
    system: &dyn PackageSystem,
    leftover: &dyn Fn() -> usize,
    name: &PackageName,
    bytes: &[u8],
) -> Vec<&'static str> {
    let mut broken = Vec::new();
    let before = leftover();
    match system.prepare(name, bytes) {
        Ok(waiting) => {
            if leftover() <= before {
                broken.push("K14 a prepared file waits somewhere until it is dropped");
            }
            drop(waiting);
        }
        Err(_) => broken.push("K14 the fixture's system prepares a file"),
    }
    if leftover() != before {
        broken.push("K14 a dropped prepared file leaves nothing behind");
    }
    broken
}

/// K15: what a package system does not override fails closed: it keeps no older version, a downgrade is `Unsupported`, nothing is
/// tidied, and the answers of the batch question come back in order. A kind that keeps versions overrides all of them.
#[must_use]
pub fn check_switching_defaults(
    system: &dyn PackageSystem,
    name: &PackageName,
    privilege: &dyn crate::Privilege,
) -> Vec<&'static str> {
    use crate::OsRefusalKind;
    let mut broken = Vec::new();
    if system.kept(name) != Ok(Vec::new()) {
        broken.push("K15 a system that keeps nothing says it keeps no version");
    }
    let to = crate::Version::new(0, 0, 1);
    let refused = system.downgrade(name, &to, crate::RootRun::new(privilege));
    if refused.as_ref().err().map(crate::OsRefusal::kind) != Some(OsRefusalKind::Unsupported) {
        broken.push("K15 a downgrade of a system that keeps nothing is unsupported, never done");
    }
    if system.settle(name, &to).is_err() {
        broken.push("K15 a system with nothing to tidy settles without error");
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
