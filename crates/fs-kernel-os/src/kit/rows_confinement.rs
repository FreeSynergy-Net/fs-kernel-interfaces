//! The row about confining the running process: K10.
//!
//! Pattern: Conformance suite - one function per row.

use std::path::{Path, PathBuf};

use crate::{Confinement, ConfinementPlan, ConfinementRefused};

/// Pattern: Test fixture (Template Method hooks) - what K10 is asked: a way, how many confinements really took effect, and the level of the
/// system under it.
pub trait ConfinementFixture {
    /// The way under test.
    fn way(&self) -> &dyn Confinement;
    /// How many confinements really took effect so far.
    fn applied(&self) -> usize;
    /// The level of the system under the way (`None`: it cannot confine).
    fn level(&self) -> Option<u8>;
}

/// K10: a plan that breaks a floor, asks no memory or too much, or needs more than the system gives is REFUSED and nothing took effect;
/// a good plan is confined and said truthfully: a system without a level reports nothing in force and what is missing, never a rule it
/// does not hold; a path a floor left out is said in the report.
#[must_use]
pub fn check_confinement(fixture: &dyn ConfinementFixture) -> Vec<&'static str> {
    let mut broken = Vec::new();
    let before = fixture.applied();
    let good = ConfinementPlan::standard(Path::new("/opt/fs/runner"));

    let mut floor = good.clone();
    floor.read.push(PathBuf::from("/home"));
    let mut dotdot = good.clone();
    dotdot.read.push(PathBuf::from("/usr/../home/x"));
    let mut proc_up = good.clone();
    proc_up.read.push(PathBuf::from("/proc/self/../1"));
    let mut memory = good.clone();
    memory.memory = 0;
    let bad_devices: Vec<ConfinementPlan> =
        ["/dev/shm", "/dev/mem", "/dev/uinput", "/dev/input/event0"]
            .iter()
            .map(|path| {
                let mut plan = good.clone();
                plan.devices.push(PathBuf::from(path));
                plan
            })
            .collect();
    let mut minimum = good.clone();
    minimum.minimum = Some(fixture.level().map_or(1, |l| l.saturating_add(1)));
    if !matches!(
        fixture.way().confine(&floor),
        Err(ConfinementRefused::Floor(_))
    ) {
        broken.push("K10 a plan that breaks a floor is refused");
    }
    if bad_devices.iter().any(|plan| {
        !matches!(
            fixture.way().confine(plan),
            Err(ConfinementRefused::Floor(_))
        )
    }) {
        broken.push("K10 a device off the allow-list or on the deny floor (/dev/shm, /dev/mem, /dev/uinput, /dev/input) is refused");
    }
    if [&dotdot, &proc_up].iter().any(|plan| {
        !matches!(
            fixture.way().confine(plan),
            Err(ConfinementRefused::Floor(_))
        )
    }) {
        broken.push("K10 a read path with `..` or `.` is refused, never normalised (/usr/../home/x, /proc/self/../1)");
    }
    if !matches!(
        fixture.way().confine(&memory),
        Err(ConfinementRefused::Memory(_))
    ) {
        broken.push("K10 a plan with no memory is refused");
    }
    if !matches!(
        fixture.way().confine(&minimum),
        Err(ConfinementRefused::Below { .. })
    ) {
        broken.push("K10 a plan that needs more than the system gives is refused");
    }
    if fixture.applied() != before {
        broken.push("K10 a refused plan changes nothing");
    }

    if let Ok(report) = fixture.way().confine(&good) {
        if let Some(level) = fixture.level() {
            if report.level != Some(level) || report.enforced.is_empty() {
                broken.push("K10 a system that confines says its level and what is in force");
            }
            if fixture.applied() != before + 1 {
                broken.push("K10 a good plan takes effect once");
            }
        } else {
            if report.level.is_some() || !report.enforced.is_empty() || report.missing.is_empty() {
                broken.push("K10 a system that cannot confine reports nothing in force and what is missing, never a rule it does not hold");
            }
            if fixture.applied() != before {
                broken.push("K10 a system that cannot confine changes nothing");
            }
        }
    } else {
        broken.push("K10 a good plan is confined or reported, not refused");
    }

    let hidden = ConfinementPlan::standard(Path::new("/home/someone/runner"));
    match fixture.way().confine(&hidden) {
        Ok(report) if fixture.level().is_some() && report.notes.is_empty() => {
            broken.push("K10 a path a floor left out is said in the report");
        }
        Err(_) => broken.push("K10 a plan with a path left out is still confined"),
        Ok(_) => {}
    }
    broken
}
