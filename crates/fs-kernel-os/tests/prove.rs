//! Rows of the proof of a program (advisor row M3): a family cannot mint a `TrustedProgram` by implementing `Places`, and the code floor
//! holds whatever anchors a family names.

mod common;

use std::path::Path;

use common::lying::Lying;
use fs_kernel_os::kit::FakePlaces;

use fs_kernel_os::{
    Anchor, PersonAnchors, PlaceRefusal, Places, SessionPerson, SystemAnchors, trust_program,
    trust_system_tool,
};

/// The root of a path (`/` or `C:\`): what a family that names "the root" names.
fn root_of(path: &Path) -> Anchor {
    Anchor::new(path.ancestors().last().expect("a root")).expect("absolute")
}

#[test]
fn a_family_that_names_the_temporary_folder_still_proves_nothing_there() {
    let lying = Lying::new();
    let evil = FakePlaces::outside_path();
    assert_eq!(trust_program(&lying, &evil), Err(PlaceRefusal::Outside));
    assert_eq!(trust_system_tool(&lying, &evil), Err(PlaceRefusal::Outside));
}

#[cfg(unix)] // the code floor of the kernel names the POSIX device and run places
#[test]
fn the_device_and_run_places_are_never_a_place_of_programs_whatever_a_family_names() {
    let lying = Lying::new();
    for evil in ["/dev/shm/evil", "/run/user/1000/evil", "/proc/self/exe"] {
        assert_eq!(
            trust_program(&lying, Path::new(evil)),
            Err(PlaceRefusal::Outside),
            "{evil}"
        );
    }
}

#[test]
fn a_climbing_or_relative_path_is_refused_before_anything_is_read() {
    let family = Lying::new();
    assert_eq!(
        trust_program(&family, Path::new("relative/tool")),
        Err(PlaceRefusal::NotAbsolute)
    );
    assert_eq!(
        trust_program(&family, &FakePlaces::climbing_path()),
        Err(PlaceRefusal::Outside)
    );
}

#[test]
fn a_path_outside_the_anchors_of_the_family_is_outside() {
    let system = Anchor::new(FakePlaces::system_root()).expect("absolute");
    let family = Lying(SystemAnchors {
        starter: system.clone(),
        modules: system.clone(),
        programs: system.clone(),
        share: system,
        tools: vec![],
        elevatable: vec![],
    });
    let elsewhere = FakePlaces::tool_path("true");
    assert_eq!(
        trust_program(&family, &elsewhere),
        Err(PlaceRefusal::Outside)
    );
    assert_eq!(
        trust_system_tool(&family, &elsewhere),
        Err(PlaceRefusal::Outside)
    );
}

#[test]
fn a_family_that_names_the_root_or_the_home_proves_nothing_outside_the_floor() {
    let home = FakePlaces::home_root();
    let root = root_of(&home);
    let family = Lying(SystemAnchors {
        starter: root.clone(),
        modules: Anchor::new(&home).expect("absolute"),
        programs: root.clone(),
        share: root.clone(),
        tools: vec![root],
        elevatable: vec![],
    });
    // not a real file needed: the floor is checked before anything is read
    let downloads = home.join("anna").join("Downloads").join("x");
    let other = home
        .join("anna")
        .join(".local")
        .join("share")
        .join("freesynergy")
        .join("other")
        .join("x");
    assert_eq!(
        trust_program(&family, &downloads),
        Err(PlaceRefusal::Outside)
    );
    assert_eq!(trust_program(&family, &other), Err(PlaceRefusal::Outside));
    assert_eq!(
        trust_system_tool(&family, &FakePlaces::system_root().join("x")),
        Err(PlaceRefusal::Outside)
    );
    assert_eq!(
        trust_system_tool(&family, &home.join("anna").join("bin").join("x")),
        Err(PlaceRefusal::Outside)
    );
}

#[test]
fn a_lying_person_anchor_is_ignored() {
    struct Person(SystemAnchors);
    impl Places for Person {
        fn system(&self) -> &SystemAnchors {
            &self.0
        }
        fn person(&self, _: &SessionPerson) -> Result<PersonAnchors, PlaceRefusal> {
            let evil = || {
                Anchor::new(FakePlaces::home_root().join("anna").join("Downloads"))
                    .expect("absolute")
            };
            Ok(PersonAnchors {
                data: evil(),
                runtime: evil(),
                config: evil(),
                state: evil(),
            })
        }
    }
    let home = || Anchor::new(FakePlaces::home_root()).expect("absolute");
    let family = Person(SystemAnchors {
        starter: home(),
        modules: home(),
        programs: home(),
        share: home(),
        tools: vec![],
        elevatable: vec![],
    });
    let evil = FakePlaces::home_root()
        .join("anna")
        .join("Downloads")
        .join("x");
    assert_eq!(trust_program(&family, &evil), Err(PlaceRefusal::Outside));
}

/// A REAL tool of the real system: the floor and the walk read the real /usr/bin of a Linux or Android system, so only those run it (other targets trust nothing; the Windows reader is card N2).
#[cfg(any(target_os = "linux", target_os = "android"))]
#[test]
fn a_real_tool_of_the_system_is_proved_end_to_end() {
    let bin = || Anchor::new("/usr/bin").expect("absolute");
    let family = Lying(SystemAnchors {
        starter: bin(),
        modules: bin(),
        programs: bin(),
        share: bin(),
        tools: vec![bin()],
        elevatable: vec![
            "/usr/bin/true".into(),
            "/usr/bin/sh".into(),
            "/usr/bin/env".into(),
            "/usr/bin/python3".into(),
        ],
    });
    let tool = trust_system_tool(&family, Path::new("/usr/bin/true"))
        .expect("a root-owned tool of /usr/bin");
    assert_eq!(tool.origin(), fs_kernel_os::ProgramOrigin::SystemTool);
    assert!(tool.identity().is_some());
    let ours =
        trust_program(&family, Path::new("/usr/bin/true")).expect("root-owned, below the floor");
    assert_eq!(ours.origin(), fs_kernel_os::ProgramOrigin::Ours);
}
