//! Pattern: Conformance suite (consumer) - rows K4 to K9 and K11 over the fakes, and the mutants they must catch.

mod common;

use common::{person, red, run};
use fs_kernel_os::OsRefusal;
use fs_kernel_os::PackageName;
use fs_kernel_os::kit::{
    FakeActivity, FakePackageSystem, FakePlaces, FakePrivilege, FakeProcesses, ProcessesCase,
    check_activity, check_elevation_stages, check_package_origin, check_package_system,
    check_package_work, check_places, check_privilege, check_process_handle, check_processes,
    check_system_tool, check_system_tool_never_started, check_trusted,
};
use fs_kernel_os::{Activity, PackageSystemName, PackageWork};
use fs_kernel_types::contract_name::CheckedName;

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
        fn ask(&self, _: &fs_kernel_os::ElevatedRun) -> Result<Ended, fs_kernel_os::OsRefusal> {
            if self.0 {
                Ok(Ended::Failed)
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

fn processes(good: FakeProcesses, blind: FakeProcesses) -> ProcessesCase {
    let program = FakePlaces::standard()
        .mint_ours(&FakePlaces::program_path("good"))
        .unwrap();
    ProcessesCase {
        good,
        blind,
        program,
        person: person("alice"),
        system_tool: FakePlaces::standard()
            .mint_tool(&FakePlaces::tool_path("good"))
            .unwrap(),
    }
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

fn pk(text: &str) -> PackageName {
    PackageName::new(text).unwrap()
}

fn system(text: &str) -> PackageSystemName {
    PackageSystemName::parse(text).unwrap()
}

#[test]
fn k8_cannot_ask_is_never_absent() {
    let ok = FakePackageSystem::new(system("rpm"), &[("fs-demo", "1.2.3")]);
    let blind = FakePackageSystem::new(system("rpm"), &[]).unaskable();
    assert_eq!(
        check_package_system(&ok, &pk("fs-none"), (&pk("fs-demo"), "1.2.3"), &blind),
        Vec::<&str>::new()
    );
    let liar = FakePackageSystem::new(system("rpm"), &[])
        .unaskable()
        .guessing_absent();
    assert!(red(check_package_system(
        &ok,
        &pk("fs-none"),
        (&pk("fs-demo"), "1.2.3"),
        &liar
    )));
}

fn work(w: PackageWork) -> FakePackageSystem {
    FakePackageSystem::new(system("rpm"), &[]).with_work(w)
}

#[test]
fn k11_a_package_manager_at_work_is_read_never_guessed() {
    let idle = work(PackageWork::Idle);
    let busy = work(PackageWork::Busy);
    let unreadable = work(PackageWork::Unknown);
    let silent = FakePackageSystem::new(system("rpm"), &[]);
    assert_eq!(
        check_package_work(&idle, &busy, &unreadable, &silent),
        Vec::<&str>::new()
    );
}

#[test]
fn k11_only_idle_settles() {
    assert!(PackageWork::Idle.settled());
    assert!(!PackageWork::Busy.settled());
    assert!(!PackageWork::Unknown.settled());
}

#[test]
fn k11_a_lock_that_cannot_be_read_and_reads_as_idle_is_caught() {
    let idle = work(PackageWork::Idle);
    let busy = work(PackageWork::Busy);
    // The MUTANT: a lock that cannot be read is answered `Idle`; so is a system that says nothing.
    let liar = work(PackageWork::Unknown).guessing_idle();
    let silent_liar = FakePackageSystem::new(system("rpm"), &[]).guessing_idle();
    let silent = FakePackageSystem::new(system("rpm"), &[]);
    assert!(red(check_package_work(&idle, &busy, &liar, &silent)));
    assert!(red(check_package_work(
        &idle,
        &busy,
        &work(PackageWork::Unknown),
        &silent_liar
    )));
}

#[test]
fn k11_a_busy_lock_that_reads_as_idle_is_caught() {
    let idle = work(PackageWork::Idle);
    let unreadable = work(PackageWork::Unknown);
    let silent = FakePackageSystem::new(system("rpm"), &[]);
    // Not a lie by guessing but a wrong answer: the "busy" system says idle.
    assert!(red(check_package_work(
        &idle,
        &work(PackageWork::Idle),
        &unreadable,
        &silent
    )));
}

#[test]
fn k9_unavailable_is_an_answer() {
    let unavailable =
        Activity::Unavailable(OsRefusal::unsupported("os.activity", "no idle protocol"));
    let (active, idle) = (
        FakeActivity::answering(Activity::Active),
        FakeActivity::answering(Activity::Idle),
    );
    assert_eq!(
        check_activity(&active, &idle, &FakeActivity::answering(unavailable)),
        Vec::<&str>::new()
    );
    assert!(red(check_activity(
        &active,
        &idle,
        &FakeActivity::answering(Activity::Active)
    )));
}

#[test]
fn k16_origin_is_the_systems_own_record_never_a_guess() {
    use fs_kernel_os::{KeyId, Origin, SignatureClaim};
    let recorded = Origin::Known {
        signatures: vec![SignatureClaim::KeyId(
            KeyId::parse("89abcdef01234567").unwrap(),
        )],
        repo: None,
    };
    let ok = FakePackageSystem::new(system("rpm"), &[("fs-demo", "1.2.3")])
        .with_origin("fs-demo", recorded.clone());
    let blind = FakePackageSystem::new(system("rpm"), &[]).unaskable();
    assert_eq!(
        check_package_origin(&ok, (&pk("fs-demo"), &recorded), &pk("fs-none"), &blind),
        Vec::<&str>::new()
    );
    let liar = FakePackageSystem::new(system("rpm"), &[("fs-demo", "1.2.3")])
        .with_origin("fs-demo", recorded.clone())
        .guessing_known();
    assert!(red(check_package_origin(
        &liar,
        (&pk("fs-demo"), &recorded),
        &pk("fs-none"),
        &blind
    )));
}

#[test]
fn k17_a_system_tool_needs_the_floor_the_owner_and_no_link() {
    assert_eq!(
        check_system_tool(&FakePlaces::standard()),
        Vec::<&str>::new()
    );
    assert!(red(check_system_tool(
        &FakePlaces::standard().forgetting_the_owner()
    )));
}

#[test]
fn k18_a_system_tool_is_never_started_as_a_persons_program() {
    let case = processes(FakeProcesses::readable(), FakeProcesses::blind());
    assert_eq!(check_system_tool_never_started(&case), Vec::<&str>::new());
    let liar = processes(
        FakeProcesses::readable().starting_system_tools(),
        FakeProcesses::blind(),
    );
    assert!(red(check_system_tool_never_started(&liar)));
}

#[test]
fn k19_a_started_program_is_held_by_its_handle_and_a_gone_one_is_never_signalled() {
    let case = processes(FakeProcesses::readable(), FakeProcesses::blind());
    assert_eq!(check_process_handle(&case), Vec::<&str>::new());
    let reused = processes(
        FakeProcesses::readable().signalling_the_dead(),
        FakeProcesses::blind(),
    );
    assert!(red(check_process_handle(&reused)));
}

#[test]
fn an_own_program_is_never_elevated() {
    // a program of ours may live where a person can write: only a tool of the system is run as root behind one prompt
    let ours = FakePlaces::standard()
        .mint_ours(&FakePlaces::program_path("good"))
        .unwrap();
    let refused = fs_kernel_os::ElevatedRun::made_up_for_kit(ours, Vec::new()).unwrap_err();
    assert_eq!(refused.kind(), fs_kernel_os::OsRefusalKind::Forbidden);
    let tool = FakePlaces::standard()
        .mint_tool(&FakePlaces::tool_path("good"))
        .unwrap();
    assert!(fs_kernel_os::ElevatedRun::made_up_for_kit(tool, Vec::new()).is_ok());
}
