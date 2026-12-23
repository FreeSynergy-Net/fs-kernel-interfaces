//! Pattern: Conformance suite (consumer) - rows K1 to K3 over a small family tree, and the mutants they must catch.

mod common;

use std::sync::Arc;

use common::{name, red, registry, tree};
use fs_kernel_os::Host;
use fs_kernel_os::HostFact;
use fs_kernel_os::kit::{
    FakeFamily, SecurityRow, check_one_family_per_host, check_root, check_security_table,
};
use fs_kernel_os::{
    DistroProfile, DistroProfiles, DistroWord, Fit, NoFamily, OsFamily, ProfileName,
};
use fs_kernel_types::contract_name::CheckedName;

fn row(family: &str, p: Option<&str>, q: Option<&str>, l: Option<&str>) -> SecurityRow {
    SecurityRow {
        family: name(family),
        privilege: p.map(name),
        processes: q.map(name),
        places: l.map(name),
    }
}

fn golden() -> Vec<SecurityRow> {
    vec![
        row("os", None, None, None),
        row("unix", None, None, None),
        row("linux", Some("linux"), Some("linux"), Some("linux")),
        row("linux-fedora", Some("linux"), Some("linux"), Some("linux")),
        row("linux-debian", Some("linux"), Some("linux"), Some("linux")),
        row("windows", Some("windows"), Some("windows"), Some("windows")),
    ]
}

fn sample(label: &str) -> ProfileName {
    ProfileName::parse(label).unwrap()
}

#[test]
fn k1_the_root_fails_closed() {
    assert_eq!(check_root(tree().root.as_ref()), Vec::<&str>::new());
}

#[test]
fn k1_a_root_that_fits_a_host_is_caught() {
    let bad = FakeFamily::new(name("os"), Vec::new(), |_| Fit::Yes);
    assert!(red(check_root(&bad)));
}

#[test]
fn k1_a_family_with_a_part_here_is_no_root() {
    assert!(red(check_root(tree().linux.as_ref())));
}

#[test]
fn a_family_that_only_extends_gets_nothing_it_does_not_inherit() {
    let t = tree();
    let child = FakeFamily::new(name("freebsd"), vec![t.unix.clone()], |_| Fit::No);
    assert!(child.privilege().is_away());
    assert!(child.processes().is_away());
    assert!(child.places().is_away());
    assert!(child.package_systems().is_empty());
    assert_eq!(child.ancestors(), vec![name("unix"), name("os")]);
}

#[test]
fn k2_the_golden_security_table_holds() {
    let t = tree();
    assert_eq!(
        check_security_table(&registry(&t, DistroProfiles::none()), &golden()),
        Vec::<&str>::new()
    );
}

#[test]
fn k2_a_changed_answer_is_red_until_the_table_changes() {
    let t = tree();
    let mut table = golden();
    table[1] = row("unix", Some("linux"), None, None);
    assert!(red(check_security_table(
        &registry(&t, DistroProfiles::none()),
        &table
    )));
    let mut extra = golden();
    extra.push(row("haiku", None, None, None));
    assert!(red(check_security_table(
        &registry(&t, DistroProfiles::none()),
        &extra
    )));
    assert!(red(check_security_table(
        &registry(&t, DistroProfiles::none()),
        &golden()[1..]
    )));
}

#[test]
fn k2_an_away_override_at_a_child_is_red() {
    // A child that declares a part `Away` although its parent has it is a change of the table, so it is red.
    let t = tree();
    let mut sneaky = FakeFamily::new(name("linux-fedora"), vec![t.linux.clone()], |_| Fit::No);
    sneaky.privilege = fs_kernel_os::kit::Stand::Away;
    let mut reg = fs_kernel_os::FamilyRegistry::new(DistroProfiles::none());
    for f in [&t.root, &t.unix, &t.linux] {
        reg.register(f.clone()).unwrap();
    }
    reg.register(Arc::new(sneaky)).unwrap();
    let broken = check_security_table(&reg, &golden()[..4]);
    assert!(red(broken));
}

fn expectations() -> Vec<(ProfileName, fs_kernel_os::FamilyName)> {
    vec![
        (sample("fedora"), name("linux-fedora")),
        (sample("rocky"), name("linux-fedora")),
        (sample("debian"), name("linux-debian")),
        (sample("ubuntu"), name("linux-debian")),
        (sample("windows"), name("windows")),
    ]
}

#[test]
fn k3_one_family_per_host_and_none_for_the_unknown() {
    let t = tree();
    let reg = registry(&t, DistroProfiles::defaults());
    assert_eq!(
        check_one_family_per_host(&reg, &expectations()),
        Vec::<&str>::new()
    );
}

#[test]
fn k3_a_wrong_expectation_is_red() {
    let t = tree();
    let reg = registry(&t, DistroProfiles::defaults());
    let mut wrong = expectations();
    wrong[0].1 = name("linux-debian");
    assert!(red(check_one_family_per_host(&reg, &wrong)));
    assert!(red(check_one_family_per_host(&reg, &expectations()[1..])));
}

#[test]
fn a_tie_of_unrelated_families_is_no_family() {
    let t = tree();
    let mut reg = registry(&t, DistroProfiles::none());
    reg.register(distro_twin(&t)).unwrap();
    let host = Host::new(
        "x86_64-unknown-linux-gnu",
        vec![HostFact::new("os-release.id", "fedora")],
    );
    match reg.pick(&host) {
        Err(NoFamily::Tie(names)) => assert_eq!(names.len(), 2),
        other => panic!("{:?}", other.map(|f| f.name().clone())),
    }
}

fn distro_twin(t: &common::Tree) -> Arc<dyn OsFamily> {
    common::distro(&t.linux, "linux-twin", "fedora")
}

#[test]
fn a_profile_adds_no_code_but_names_a_family() {
    let t = tree();
    let alma = DistroProfile::new(
        ProfileName::parse("alma").unwrap(),
        vec![DistroWord::parse("alma").unwrap()],
        name("linux-fedora"),
    );
    let table = DistroProfiles::from_toml(
        "[[profile]]\nname = \"alma\"\nmatches = [\"alma\"]\nfamily = \"linux-fedora\"\n",
    )
    .unwrap();
    assert_eq!(table.rows(), &[alma]);
    let host = Host::new(
        "x86_64-unknown-linux-gnu",
        vec![HostFact::new("os-release.id", "alma")],
    );
    let reg = registry(&t, table);
    assert_eq!(reg.pick(&host).unwrap().name(), &name("linux-fedora"));
}

#[test]
fn a_profile_that_names_an_unknown_family_fits_nothing() {
    let t = tree();
    let table = DistroProfiles::from_toml(
        "[[profile]]\nname = \"alma\"\nmatches = [\"alma\"]\nfamily = \"linux-nothing\"\n",
    )
    .unwrap();
    let host = Host::new(
        "x86_64-unknown-linux-gnu",
        vec![HostFact::new("os-release.id", "alma")],
    );
    // `linux` and `unix` fit by the triplet; the most derived of them is `linux`, not a guess about the distro.
    assert_eq!(
        registry(&t, table).pick(&host).unwrap().name(),
        &name("linux")
    );
}

#[test]
fn a_second_family_under_a_name_is_refused() {
    let t = tree();
    let mut reg = registry(&t, DistroProfiles::none());
    assert!(reg.register(t.linux.clone()).is_err());
}

#[test]
fn the_link_is_a_part_and_the_root_answers_it_away() {
    let root = FakeFamily::root(name("os"));
    assert!(root.link().is_away());
    let child = FakeFamily::new(
        name("linux"),
        vec![Arc::new(FakeFamily::root(name("os")))],
        |_| Fit::No,
    );
    assert!(
        child.link().is_away(),
        "no family on the way up offers a link: fail closed"
    );
}
