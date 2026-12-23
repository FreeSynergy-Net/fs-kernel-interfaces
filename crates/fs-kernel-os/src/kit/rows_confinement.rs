//! The row about confining the running process: K10.
//!
//! Pattern: Conformance suite - one function per row; the refusals are a table (a plan, what must refuse it, the broken row's words).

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
    /// Make `at` a link to `to` in the world the way sees; `false` when the fixture cannot (the symlink row is then skipped).
    fn link(&self, at: &Path, to: &Path) -> bool;
}

/// A plan the way must refuse: how to tell it, and the words of the broken row.
type OsRefusal = (
    ConfinementPlan,
    fn(&ConfinementRefused) -> bool,
    &'static str,
);

fn is_floor(why: &ConfinementRefused) -> bool {
    matches!(why, ConfinementRefused::Floor(_))
}

fn with_read(good: &ConfinementPlan, path: &str) -> ConfinementPlan {
    let mut plan = good.clone();
    plan.read.push(PathBuf::from(path));
    plan
}

fn with_device(good: &ConfinementPlan, path: &str) -> ConfinementPlan {
    let mut plan = good.clone();
    plan.devices.push(PathBuf::from(path));
    plan
}

/// The plans that must be refused, in the order of the rows.
fn refusals(good: &ConfinementPlan, level: Option<u8>, linkable: bool) -> Vec<OsRefusal> {
    let mut wide = good.clone();
    wide.device_rights.make = true;
    let mut no_memory = good.clone();
    no_memory.memory = 0;
    let mut minimum = good.clone();
    minimum.minimum = Some(level.map_or(1, |l| l.saturating_add(1)));
    let mut rows: Vec<OsRefusal> = vec![
        (
            with_read(good, "/home"),
            is_floor,
            "K10 a plan that breaks a floor is refused",
        ),
        (
            with_read(good, "/usr/../home/x"),
            is_floor,
            "K10 a read path with `..` or `.` is refused, never normalised",
        ),
        (
            with_read(good, "/proc/self/../1"),
            is_floor,
            "K10 a read path with `..` or `.` is refused, never normalised",
        ),
        (
            with_device(good, "/dev/shm"),
            is_floor,
            "K10 a device off the allow-list or on the deny floor (/dev/shm, /dev/mem, /dev/uinput, /dev/input) is refused",
        ),
        (
            with_device(good, "/dev/mem"),
            is_floor,
            "K10 a device off the allow-list or on the deny floor (/dev/shm, /dev/mem, /dev/uinput, /dev/input) is refused",
        ),
        (
            with_device(good, "/dev/uinput"),
            is_floor,
            "K10 a device off the allow-list or on the deny floor (/dev/shm, /dev/mem, /dev/uinput, /dev/input) is refused",
        ),
        (
            with_device(good, "/dev/input/event0"),
            is_floor,
            "K10 a device off the allow-list or on the deny floor (/dev/shm, /dev/mem, /dev/uinput, /dev/input) is refused",
        ),
        (
            wide,
            |why| matches!(why, ConfinementRefused::Rights(_)),
            "K10 a device gets read, write and ioctl only; make, remove, truncate or refer is refused",
        ),
        (
            no_memory,
            |why| matches!(why, ConfinementRefused::Memory(_)),
            "K10 a plan with no memory is refused",
        ),
        (
            minimum,
            |why| matches!(why, ConfinementRefused::Below { .. }),
            "K10 a plan that needs more than the system gives is refused",
        ),
    ];
    if linkable {
        rows.push((with_read(good, "/opt/fs/runner/lib"), is_floor, "K10 a link into a private root is refused after resolving (/opt/fs/runner/lib -> /home/..)"));
    }
    rows
}

/// K10: a plan that breaks a floor (also through `..` or a link), lists a device off the allow-list, gives a device more than read, write and
/// ioctl, asks no memory or needs more than the system gives is REFUSED and nothing took effect; a good plan is confined and said
/// truthfully: a system without a level reports nothing in force and what is missing, never a rule it does not hold; a path a floor left out
/// is said in the report.
#[must_use]
pub fn check_confinement(fixture: &dyn ConfinementFixture) -> Vec<&'static str> {
    let mut broken = Vec::new();
    let before = fixture.applied();
    let good = ConfinementPlan::standard(Path::new("/opt/fs/runner"));
    let linkable = fixture.link(
        Path::new("/opt/fs/runner/lib"),
        Path::new("/home/someone/x"),
    );
    for (plan, expected, words) in refusals(&good, fixture.level(), linkable) {
        if !fixture
            .way()
            .confine(&plan)
            .is_err_and(|why| expected(&why))
            && !broken.contains(&words)
        {
            broken.push(words);
        }
    }
    if fixture.applied() != before {
        broken.push("K10 a refused plan changes nothing");
    }
    good_plan_rows(fixture, &good, before, &mut broken);
    broken
}

/// The rows about a plan that is allowed: what the report says, and that a path a floor left out is said.
fn good_plan_rows(
    fixture: &dyn ConfinementFixture,
    good: &ConfinementPlan,
    before: usize,
    broken: &mut Vec<&'static str>,
) {
    if let Ok(report) = fixture.way().confine(good) {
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
}
