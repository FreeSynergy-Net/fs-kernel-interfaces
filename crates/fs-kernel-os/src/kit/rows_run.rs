//! The rows about running things: K4, K7, K8 and K9.
//!
//! Pattern: Conformance suite - one function per row.

use crate::{ElevatedRun, ElevationEnd, ElevationStage, Ended, Privilege};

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
    /// The next granted run passes the time bound and ends as timed out.
    fn time_out_next_run(&self);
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
    let mut seen = Vec::new();
    fixture.time_out_next_run();
    let _ = fixture
        .privilege()
        .ask_observed(&run, &mut |stage| seen.push(stage));
    if seen.last() != Some(&ElevationStage::Ended(ElevationEnd::Ran(Ended::TimedOut))) {
        broken.push("K13 a run past the time bound ends as Ended(TimedOut), never as Failed");
    }
    broken
}
