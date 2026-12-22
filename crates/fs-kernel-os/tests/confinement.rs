//! Pattern: Conformance suite (value object) - the floors of a confinement plan hold whatever a profile writes into the data.

use std::path::{Path, PathBuf};

use fs_kernel_os::{ConfinementPlan, ConfinementRefused};

fn plan() -> ConfinementPlan {
    ConfinementPlan::standard(Path::new("/opt/fs/runner"))
}

#[test]
fn the_standard_plan_keeps_its_floors() {
    assert_eq!(plan().check(), Ok(()));
}

#[test]
fn a_private_folder_as_own_folder_is_left_out_and_said() {
    let plan = ConfinementPlan::standard(Path::new("/home/someone/runner"));
    assert_eq!(plan.left_out, vec![PathBuf::from("/home/someone/runner")]);
    assert_eq!(plan.check(), Ok(()));
}

#[test]
fn every_private_root_and_the_root_itself_is_refused() {
    for bad in [
        "/",
        "/home",
        "/home/x",
        "/tmp",
        "/run/user/1000",
        "/proc",
        "/var/tmp/a",
        "relative",
    ] {
        let mut plan = plan();
        plan.read.push(PathBuf::from(bad));
        assert_eq!(
            plan.check(),
            Err(ConfinementRefused::Floor(bad.into())),
            "{bad}"
        );
    }
}

#[test]
fn proc_self_is_allowed_but_a_folder_above_a_private_root_is_not() {
    let mut plan = plan();
    plan.read.push(PathBuf::from("/proc/self/maps"));
    assert_eq!(plan.check(), Ok(()));
    plan.read.push(PathBuf::from("/run"));
    assert_eq!(plan.check(), Err(ConfinementRefused::Floor("/run".into())));
}

#[test]
fn memory_is_never_nothing_and_never_above_the_floor() {
    for bytes in [0, (16u64 << 30) + 1] {
        let mut plan = plan();
        plan.memory = bytes;
        assert_eq!(plan.check(), Err(ConfinementRefused::Memory(bytes)));
    }
}

#[test]
fn a_device_must_lie_below_dev_and_never_be_dev_itself() {
    for bad in ["/dev", "/etc/passwd", "dev/null"] {
        let mut plan = plan();
        plan.devices.push(PathBuf::from(bad));
        assert_eq!(
            plan.check(),
            Err(ConfinementRefused::Floor(bad.into())),
            "{bad}"
        );
    }
}

#[test]
fn the_minimum_is_refused_below_and_best_effort_accepts_nothing() {
    let mut plan = plan();
    assert_eq!(plan.minimum_met(None), Ok(()));
    plan.minimum = Some(3);
    assert_eq!(plan.minimum_met(Some(3)), Ok(()));
    assert_eq!(
        plan.minimum_met(Some(2)),
        Err(ConfinementRefused::Below { wanted: 3, got: 2 })
    );
    assert_eq!(
        plan.minimum_met(None),
        Err(ConfinementRefused::Below { wanted: 3, got: 0 })
    );
}
