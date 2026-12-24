//! Pattern: Conformance suite (consumer) - rows K4 to K7 over the fakes (privilege, places, processes), and the mutants they must catch.

mod common;

use common::{processes, red, run};
use fs_kernel_os::kit::{
    FakePlaces, FakePrivilege, FakeProcesses, check_elevation_stages, check_places,
    check_privilege, check_processes, check_trusted,
};

#[test]
fn k4_privilege_asks_every_time() {
    assert_eq!(
        check_privilege(&FakePrivilege::new(run())),
        Vec::<&str>::new()
    );
}

#[test]
fn k4_a_cached_yes_is_caught() {
    assert!(red(check_privilege(
        &FakePrivilege::new(run()).with_cached_yes()
    )));
}

#[test]
fn k12_elevation_stages_are_reported_in_order() {
    assert_eq!(
        check_elevation_stages(&FakePrivilege::new(run())),
        Vec::<&str>::new()
    );
}

#[test]
fn k12_asking_after_the_run_started_is_caught() {
    assert!(red(check_elevation_stages(
        &FakePrivilege::new(run()).with_late_asking()
    )));
}

#[test]
fn k12_a_not_asked_reported_as_cancelled_is_caught() {
    assert!(red(check_elevation_stages(
        &FakePrivilege::new(run()).with_not_asked_as_cancelled()
    )));
}

#[test]
fn k12_a_cancel_reported_as_failed_is_caught() {
    assert!(red(check_elevation_stages(
        &FakePrivilege::new(run()).with_cancel_as_failed()
    )));
}

#[test]
fn k12_the_default_reports_running_then_ended_and_blocked_on_error() {
    use fs_kernel_os::{ElevationEnd, ElevationStage, Ended, Privilege};
    struct Plain(bool);
    impl Privilege for Plain {
        fn ask(
            &self,
            _: &fs_kernel_os::ElevatedRun,
        ) -> Result<fs_kernel_os::Finished, fs_kernel_os::OsRefusal> {
            if self.0 {
                Ok(fs_kernel_os::Finished::silent(Ended::Failed))
            } else {
                Err(fs_kernel_os::OsRefusal::forbidden("no"))
            }
        }
    }
    let mut seen = Vec::new();
    let _ = Plain(true).ask_observed(&run(), &mut |s| seen.push(s));
    assert_eq!(
        seen,
        [
            ElevationStage::Running,
            ElevationStage::Ended(ElevationEnd::Ran(Ended::Failed))
        ]
    );
    let mut seen = Vec::new();
    let _ = Plain(false).ask_observed(&run(), &mut |s| seen.push(s));
    assert_eq!(seen, [ElevationStage::Ended(ElevationEnd::Blocked)]);
}

#[test]
fn k5_only_a_proved_program_is_trusted() {
    assert_eq!(check_trusted(&FakePlaces::standard()), Vec::<&str>::new());
}

#[test]
fn k5_a_places_that_forgets_who_may_write_is_caught() {
    assert!(red(check_trusted(&FakePlaces::standard().lax())));
}

#[test]
fn a_climbing_path_is_never_below_a_place() {
    let places = FakePlaces::standard();
    assert!(places.mint_ours(&FakePlaces::climbing_path()).is_err());
}

#[test]
fn k6_places_are_floors_apart_and_ignore_the_environment() {
    assert_eq!(check_places(&FakePlaces::standard()), Vec::<&str>::new());
}

#[test]
fn k6_an_environment_variable_that_moves_an_anchor_is_caught() {
    assert!(red(check_places(
        &FakePlaces::standard().reading_the_environment()
    )));
}

#[test]
fn k6_two_persons_sharing_an_anchor_is_caught() {
    assert!(red(check_places(
        &FakePlaces::standard().with_shared_data()
    )));
}

#[test]
fn k7_processes_start_as_the_person_and_blind_means_unknown() {
    let case = processes(FakeProcesses::readable(), FakeProcesses::blind());
    assert_eq!(check_processes(&case), Vec::<&str>::new());
}

#[test]
fn k7_starting_as_root_is_caught() {
    let case = processes(
        FakeProcesses::readable().starting_as_root(),
        FakeProcesses::blind(),
    );
    assert!(red(check_processes(&case)));
}

#[test]
fn k7_a_guess_when_blind_is_caught() {
    let case = processes(
        FakeProcesses::readable(),
        FakeProcesses::blind().guessing_no_when_blind(),
    );
    assert!(red(check_processes(&case)));
}
