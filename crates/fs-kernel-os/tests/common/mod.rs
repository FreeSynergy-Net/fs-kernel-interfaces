//! Pattern: Test double - the family tree of the tests: os <- unix <- linux <- linux-fedora / linux-debian, os <- windows.
#![allow(dead_code)]

pub mod lying;

use std::sync::Arc;

use fs_kernel_os::Host;
use fs_kernel_os::HostFact;
use fs_kernel_os::kit::{
    FakeActivity, FakeFamily, FakePlaces, FakePrivilege, FakeProcesses, ProcessesCase, Stand,
};
use fs_kernel_os::{
    Activity, DistroProfiles, ElevatedRun, FamilyName, FamilyRegistry, Fit, OsFamily, SessionPerson,
};
use fs_kernel_types::contract_name::CheckedName;

pub fn name(text: &str) -> FamilyName {
    FamilyName::parse(text).unwrap()
}

pub fn person(text: &str) -> SessionPerson {
    SessionPerson::parse(text).unwrap()
}

fn says(host: &Host, fact: &str, word: &str) -> bool {
    host.facts
        .iter()
        .filter(|v: &&HostFact| v.name == fact)
        .any(|v| v.text.split_whitespace().any(|w| w == word))
}

fn triplet_has(host: &Host, part: &str) -> Fit {
    if host.triplet.contains(part) {
        Fit::Yes
    } else {
        Fit::No
    }
}

/// A proved tool of the system of the fake places (only a system tool is elevated).
pub fn run() -> ElevatedRun {
    let program = FakePlaces::standard()
        .mint_tool(&FakePlaces::tool_path("good"))
        .unwrap();
    ElevatedRun::made_up_for_kit(program, Vec::new()).unwrap()
}

pub fn root() -> Arc<dyn OsFamily> {
    Arc::new(FakeFamily::root(name("os")))
}

pub fn unix(root: &Arc<dyn OsFamily>) -> Arc<dyn OsFamily> {
    // Abstract: no host IS "unix"; only its kinds fit (macOS and the BSDs have no family yet).
    let mut family = FakeFamily::new(name("unix"), vec![root.clone()], |_| Fit::No);
    family.privilege = Stand::Away;
    family.processes = Stand::Away;
    Arc::new(family)
}

pub fn linux(unix: &Arc<dyn OsFamily>) -> Arc<dyn OsFamily> {
    let mut family = FakeFamily::new(name("linux"), vec![unix.clone()], |h| {
        triplet_has(h, "linux")
    });
    family.privilege = Stand::Own(Arc::new(FakePrivilege::new(run())));
    family.processes = Stand::Own(Arc::new(FakeProcesses::readable()));
    family.places = Stand::Own(Arc::new(FakePlaces::standard()));
    family.activity = Stand::Own(Arc::new(FakeActivity::answering(Activity::Active)));
    Arc::new(family)
}

pub fn distro(parent: &Arc<dyn OsFamily>, family: &str, word: &'static str) -> Arc<dyn OsFamily> {
    Arc::new(FakeFamily::new(
        name(family),
        vec![parent.clone()],
        move |h| {
            if says(h, "os-release.id", word) || says(h, "os-release.id-like", word) {
                Fit::Yes
            } else {
                Fit::No
            }
        },
    ))
}

pub fn windows(root: &Arc<dyn OsFamily>) -> Arc<dyn OsFamily> {
    let mut family = FakeFamily::new(name("windows"), vec![root.clone()], |h| {
        triplet_has(h, "windows")
    });
    family.privilege = Stand::Own(Arc::new(FakePrivilege::new(run())));
    family.processes = Stand::Own(Arc::new(FakeProcesses::readable()));
    family.places = Stand::Own(Arc::new(FakePlaces::standard()));
    Arc::new(family)
}

pub struct Tree {
    pub root: Arc<dyn OsFamily>,
    pub unix: Arc<dyn OsFamily>,
    pub linux: Arc<dyn OsFamily>,
    pub fedora: Arc<dyn OsFamily>,
    pub debian: Arc<dyn OsFamily>,
    pub windows: Arc<dyn OsFamily>,
}

pub fn tree() -> Tree {
    let root = root();
    let unix = unix(&root);
    let linux = linux(&unix);
    Tree {
        fedora: distro(&linux, "linux-fedora", "fedora"),
        debian: distro(&linux, "linux-debian", "debian"),
        windows: windows(&root),
        root,
        unix,
        linux,
    }
}

pub fn registry(tree: &Tree, profiles: DistroProfiles) -> FamilyRegistry {
    let mut registry = FamilyRegistry::new(profiles);
    for family in [
        &tree.root,
        &tree.unix,
        &tree.linux,
        &tree.fedora,
        &tree.debian,
        &tree.windows,
    ] {
        registry.register(family.clone()).unwrap();
    }
    registry
}

/// Whether a kit run found broken rows.
pub fn red(rows: impl AsRef<[&'static str]>) -> bool {
    !rows.as_ref().is_empty()
}

/// A case for the process rows: a readable and a blind fake, one program of ours and one system tool.
pub fn processes(good: FakeProcesses, blind: FakeProcesses) -> ProcessesCase {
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
