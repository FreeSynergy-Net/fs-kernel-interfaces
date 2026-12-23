//! Floor rows of the rules around a package system, moved from `fs-lib-package-command` (tests/native.rs, tests/transaction.rs,
//! fake/rules.rs, 24.12.2026). The assertions are the old ones; the entry point is now `Native` over a `PackageSystem` and an
//! `Order` (the door that builds an order from a command text stays in `fs-module-packages` with its own tests).

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::Path;
use std::sync::{Arc, Mutex};

use fs_kernel_os::{
    ElevatedRun, Ended, Native, Order, OsRefusal, OsRefusalKind, PackageName, PackageSystem,
    PackageSystemName, Prepared, Presence, Privilege, RootRun, Together, Version,
};
use fs_kernel_registry::Keyed;
use fs_kernel_signing::{
    Digest, Fingerprint, Purpose, Staged, Verified, Verifier, VerifyError, VerifyRequest,
};
use fs_kernel_types::contract_name::CheckedName;

/// The host's privilege: the person always agrees; nothing runs (the pretended kinds never use their handle).
struct Agrees;
impl Privilege for Agrees {
    fn ask(&self, _run: &ElevatedRun) -> Result<Ended, OsRefusal> {
        Ok(Ended::Succeeded)
    }
}

const ONE: Version = Version::new(1, 0, 0);
const TWO: Version = Version::new(2, 0, 0);

struct Signer;
impl Keyed for Signer {
    fn key(&self) -> &'static str {
        "conformance"
    }
}
impl Verifier for Signer {
    fn verify(&self, request: &VerifyRequest<'_>) -> Result<Verified, VerifyError> {
        Verified::by(
            self,
            request.purpose,
            request.digest.clone(),
            Fingerprint::parse(&"0".repeat(40)).expect("a fingerprint"),
        )
        .ok_or(VerifyError::Missing)
    }
}

/// The bytes of a pretended package are `name|version`; the proof is for exactly these bytes.
fn staged(text: &str) -> Staged {
    let digest = Digest::of(text.as_bytes());
    let purpose = Purpose::parse("package").expect("a purpose");
    let proof = Signer
        .verify(&VerifyRequest::new(Path::new("test"), &digest, &purpose))
        .expect("the test signer vouches");
    Staged::new(proof, text.as_bytes().to_vec()).expect("the hash of these bytes")
}

fn name(text: &str) -> PackageName {
    PackageName::new(text).expect("a name")
}

/// Where an install that says it went well lands.
#[derive(Clone, Copy, Default)]
enum Lands {
    /// At what the file holds.
    #[default]
    AsFile,
    /// Removed again.
    Removed,
    /// At this version, whatever the file holds.
    At(Version),
}

/// What the pretended system has and does.
// each flag is one switch of a test double, independent of the others
#[allow(clippy::struct_excessive_bools)]
#[derive(Default)]
struct World {
    installed: BTreeMap<String, Version>,
    /// This many installs go well, the one after fails.
    fail_after: Option<usize>,
    /// The system installs several files in one run.
    at_once: bool,
    together_runs: usize,
    /// The next install fails and changes nothing.
    fail: bool,
    /// A failing install leaves this behind.
    half: Option<Version>,
    /// Where an install that says it went well lands.
    lands: Lands,
    mute: bool,
    installs: usize,
    removes: usize,
    waiting: usize,
    /// The older versions the pretended system keeps beside the active one.
    kept: Vec<Version>,
    downgrades: usize,
    /// The MUTANT: a prepared file stays after the drop.
    leaky: bool,
}

impl World {
    fn switch(&mut self, name: &str, version: Option<Version>) -> Result<(), OsRefusal> {
        if let Some(left) = self.fail_after {
            self.fail_after = left.checked_sub(1);
            if left == 0 {
                return Err(OsRefusal::failed("boom"));
            }
        }
        if std::mem::take(&mut self.fail) {
            if let Some(half) = self.half {
                self.installed.insert(name.to_owned(), half);
            }
            return Err(OsRefusal::failed("boom"));
        }
        let landed = match self.lands {
            Lands::AsFile => version,
            Lands::Removed => None,
            Lands::At(v) => Some(v),
        };
        match landed {
            Some(v) => self.installed.insert(name.to_owned(), v),
            None => self.installed.remove(name),
        };
        Ok(())
    }
}

#[derive(Clone)]
struct Pretend(Arc<Mutex<World>>);

struct File<'a> {
    of: &'a Pretend,
    text: String,
}

impl Drop for File<'_> {
    fn drop(&mut self) {
        let mut world = self.of.0.lock().unwrap();
        if !world.leaky {
            world.waiting -= 1;
        }
    }
}

impl Prepared for File<'_> {
    fn holds(&self) -> Result<(PackageName, Option<Version>), OsRefusal> {
        let (n, v) = self
            .text
            .split_once('|')
            .ok_or_else(|| OsRefusal::failed("unreadable"))?;
        let n = PackageName::new(n).ok_or_else(|| OsRefusal::failed("unreadable"))?;
        Ok((n, Version::parse(v)))
    }

    fn install(&self, _root: RootRun<'_>) -> Result<(), OsRefusal> {
        let (n, v) = self.holds()?;
        let mut world = self.of.0.lock().unwrap();
        world.installs += 1;
        world.switch(n.as_str(), v)
    }

    fn operand(&self) -> Option<&OsStr> {
        Some(OsStr::new(&self.text))
    }
}

impl Together for Pretend {
    fn install(&self, files: &[&OsStr], _root: RootRun<'_>) -> Result<(), OsRefusal> {
        let mut world = self.0.lock().unwrap();
        world.together_runs += 1;
        for file in files {
            let text = file.to_str().unwrap_or_default();
            let (n, v) = text.split_once('|').unwrap_or_default();
            world.switch(n, Version::parse(v))?;
        }
        Ok(())
    }
}

impl PackageSystem for Pretend {
    fn name(&self) -> &PackageSystemName {
        static NAME: std::sync::OnceLock<PackageSystemName> = std::sync::OnceLock::new();
        NAME.get_or_init(|| PackageSystemName::parse("pretend").unwrap())
    }

    fn state(&self, name: &PackageName) -> Result<Presence, OsRefusal> {
        let world = self.0.lock().unwrap();
        if world.mute {
            return Err(OsRefusal::failed("mute"));
        }
        Ok(world
            .installed
            .get(name.as_str())
            .map_or(Presence::Absent, |v| Presence::present(&v.to_string())))
    }

    fn prepare<'a>(
        &'a self,
        _name: &PackageName,
        bytes: &[u8],
    ) -> Result<Box<dyn Prepared + 'a>, OsRefusal> {
        self.0.lock().unwrap().waiting += 1;
        Ok(Box::new(File {
            of: self,
            text: String::from_utf8_lossy(bytes).into_owned(),
        }))
    }

    fn remove(&self, name: &PackageName, _root: RootRun<'_>) -> Result<(), OsRefusal> {
        let mut world = self.0.lock().unwrap();
        world.removes += 1;
        if std::mem::take(&mut world.fail) {
            return Err(OsRefusal::failed("boom"));
        }
        world.installed.remove(name.as_str());
        Ok(())
    }

    fn kept(&self, _name: &PackageName) -> Result<Vec<Version>, OsRefusal> {
        Ok(self.0.lock().unwrap().kept.clone())
    }

    fn downgrade(
        &self,
        name: &PackageName,
        to: &Version,
        _root: RootRun<'_>,
    ) -> Result<(), OsRefusal> {
        let mut world = self.0.lock().unwrap();
        world.downgrades += 1;
        world.installed.insert(name.as_str().to_owned(), *to);
        Ok(())
    }

    fn together(&self) -> Option<&dyn Together> {
        self.0
            .lock()
            .unwrap()
            .at_once
            .then_some(self as &dyn Together)
    }
}

fn bench() -> (Native<Pretend>, Pretend) {
    let system = Pretend(Arc::new(Mutex::new(World::default())));
    (Native::new(system.clone()), system)
}

fn at(version: Version) -> Presence {
    Presence::present(&version.to_string())
}

fn place(native: &Native<Pretend>, file: &str, version: Version) -> Result<(), OsRefusal> {
    let bytes = staged(file);
    let tasks = name("tasks");
    native.place(&Order::new(&tasks, version, &bytes, ""), &Agrees)
}

#[test]
fn a_file_that_is_not_what_was_asked_never_reaches_the_package_manager() {
    let (native, world) = bench();
    for file in ["other|2.0.0", "tasks|1.0.0", "tasks|new", "tasks"] {
        let told = place(&native, file, TWO).unwrap_err();
        let why = if file.contains('|') {
            OsRefusalKind::NotAsked
        } else {
            OsRefusalKind::Failed
        };
        assert_eq!(told.kind(), why, "{file}");
    }
    let w = world.0.lock().unwrap();
    assert_eq!((w.installs, w.waiting), (0, 0));
    assert_eq!(native.replaced(&name("tasks")), None);
}

#[test]
fn a_run_that_says_ok_must_have_arrived_and_the_fact_stays() {
    for lands in [Lands::At(ONE), Lands::Removed] {
        let (native, world) = bench();
        world
            .0
            .lock()
            .unwrap()
            .installed
            .insert("tasks".into(), ONE);
        world.0.lock().unwrap().lands = lands;
        let told = place(&native, "tasks|2.0.0", TWO);
        assert_eq!(told.unwrap_err().detail(), "not-as-asked");
        assert_eq!(native.replaced(&name("tasks")), Some(at(ONE)));
        assert_eq!(world.0.lock().unwrap().waiting, 0);
    }
}

#[test]
fn a_system_that_cannot_be_asked_or_a_cancel_starts_nothing() {
    let (native, world) = bench();
    world.0.lock().unwrap().mute = true;
    assert_eq!(
        place(&native, "tasks|1.0.0", ONE).unwrap_err().detail(),
        "mute"
    );
    world.0.lock().unwrap().mute = false;
    let bytes = staged("tasks|1.0.0");
    bytes.withdraw();
    let tasks = name("tasks");
    let told = native
        .place(&Order::new(&tasks, ONE, &bytes, ""), &Agrees)
        .unwrap_err();
    assert_eq!(told.kind(), OsRefusalKind::Cancelled);
    let w = world.0.lock().unwrap();
    assert_eq!((w.installs, w.waiting), (0, 0));
    assert_eq!(native.replaced(&tasks), None);
}

#[test]
fn the_way_back_never_downgrades_and_a_half_run_may_be_taken_away() {
    let (native, world) = bench();
    let tasks = name("tasks");
    place(&native, "tasks|1.0.0", ONE).unwrap();
    place(&native, "tasks|2.0.0", TWO).unwrap();
    // a way back to an older version is the person's decision, never done here
    assert_eq!(
        native
            .go_back(&tasks, &at(ONE), &Agrees)
            .unwrap_err()
            .detail(),
        "not-restored"
    );
    assert_eq!(native.replaced(&tasks), Some(at(ONE)));
    // a failed run that changed nothing keeps the earlier fact
    world.0.lock().unwrap().fail = true;
    assert_eq!(
        place(&native, "tasks|3.0.0", Version::new(3, 0, 0))
            .unwrap_err()
            .detail(),
        "boom"
    );
    assert_eq!(native.replaced(&tasks), Some(at(ONE)));
    assert_eq!(native.go_back(&tasks, &Presence::Absent, &Agrees), Ok(()));
    // a failed run that left something behind keeps what was there before it: nothing
    world.0.lock().unwrap().installed.clear();
    {
        let mut w = world.0.lock().unwrap();
        w.fail = true;
        w.half = Some(TWO);
    }
    assert!(place(&native, "tasks|2.0.0", TWO).is_err());
    assert_eq!(native.replaced(&tasks), Some(Presence::Absent));
    // the removal does not go through: the fact stays and the answer says so
    world.0.lock().unwrap().fail = true;
    assert_eq!(native.remove(&tasks, &Agrees).unwrap_err().detail(), "boom");
    assert_eq!(native.remove(&tasks, &Agrees), Ok(()));
    assert_eq!(world.0.lock().unwrap().installed.get("tasks"), None);
}

#[test]
fn a_removal_of_what_is_not_installed_is_not_found() {
    let (native, world) = bench();
    let told = native.remove(&name("tasks"), &Agrees).unwrap_err();
    assert_eq!(told.kind(), OsRefusalKind::NotFound);
    assert_eq!(world.0.lock().unwrap().removes, 0);
}

#[test]
fn several_packages_reach_the_system_in_one_run_or_one_by_one() {
    for at_once in [true, false] {
        let (native, world) = bench();
        world.0.lock().unwrap().at_once = at_once;
        let (tasks, sample) = (name("tasks"), name("sample"));
        let (a, b) = (staged("tasks|1.0.0"), staged("sample|2.0.0"));
        let orders = [
            Order::new(&tasks, ONE, &a, ""),
            Order::new(&sample, TWO, &b, ""),
        ];
        assert_eq!(
            native.commit(&orders, &Agrees).unwrap(),
            "tasks=1.0.0 sample=2.0.0"
        );
        let w = world.0.lock().unwrap();
        assert_eq!(w.together_runs, usize::from(at_once));
        assert_eq!(w.waiting, 0);
    }
}

#[test]
fn a_commit_that_does_not_arrive_puts_back_what_was_switched() {
    let (native, world) = bench();
    world.0.lock().unwrap().fail_after = Some(1);
    let (tasks, sample) = (name("tasks"), name("sample"));
    let (a, b) = (staged("tasks|1.0.0"), staged("sample|2.0.0"));
    let orders = [
        Order::new(&tasks, ONE, &a, ""),
        Order::new(&sample, TWO, &b, ""),
    ];
    let told = native.commit(&orders, &Agrees).unwrap_err();
    assert_eq!(told.detail(), "boom");
    assert!(world.0.lock().unwrap().installed.is_empty());
    assert_eq!(native.replaced(&tasks), None);
}

#[test]
fn a_withdrawal_before_the_commit_switches_nothing() {
    let (native, world) = bench();
    let tasks = name("tasks");
    let a = staged("tasks|1.0.0");
    a.withdraw();
    let told = native
        .commit(&[Order::new(&tasks, ONE, &a, "")], &Agrees)
        .unwrap_err();
    assert_eq!(told.kind(), OsRefusalKind::Cancelled);
    assert_eq!(world.0.lock().unwrap().installs, 0);
}

#[test]
fn k14_a_dropped_prepared_file_leaves_nothing_behind() {
    use fs_kernel_os::kit::check_prepared_drop;
    let (_, system) = bench();
    let waiting = || system.0.lock().unwrap().waiting;
    assert_eq!(
        check_prepared_drop(&system, &waiting, &name("tasks"), b"tasks|1.0.0"),
        Vec::<&str>::new()
    );
    // a mutant that keeps the file after the drop is caught
    let (_, leaky) = bench();
    leaky.0.lock().unwrap().leaky = true;
    let kept = || leaky.0.lock().unwrap().waiting;
    assert_ne!(
        check_prepared_drop(&leaky, &kept, &name("tasks"), b"tasks|1.0.0"),
        Vec::<&str>::new()
    );
}

#[test]
fn a_failed_run_never_ends_on_an_older_kept_version() {
    let (native, world) = bench();
    let tasks = name("tasks");
    {
        let mut w = world.0.lock().unwrap();
        w.installed.insert("tasks".into(), TWO);
        w.kept = vec![ONE];
        w.fail = true;
        w.half = Some(ONE);
    }
    let (a, b) = (staged("tasks|3.0.0"), staged("sample|1.0.0"));
    let sample = name("sample");
    let orders = [
        Order::new(&tasks, Version::new(3, 0, 0), &a, ""),
        Order::new(&sample, ONE, &b, ""),
    ];
    assert!(native.commit(&orders, &Agrees).is_err());
    world.0.lock().unwrap().fail = true;
    assert!(native.place(&orders[0], &Agrees).is_err());
    assert_eq!(world.0.lock().unwrap().downgrades, 0);
}

#[test]
fn a_downgrade_is_the_persons_word_and_only_to_a_kept_version() {
    let (native, world) = bench();
    let tasks = name("tasks");
    world
        .0
        .lock()
        .unwrap()
        .installed
        .insert("tasks".into(), TWO);
    world.0.lock().unwrap().kept = vec![ONE];
    let told = native
        .downgrade(&tasks, &Version::new(0, 9, 0), &Agrees)
        .unwrap_err();
    assert_eq!(told.kind(), OsRefusalKind::NotFound);
    assert_eq!(world.0.lock().unwrap().downgrades, 0);
    native.downgrade(&tasks, &ONE, &Agrees).unwrap();
    assert_eq!(world.0.lock().unwrap().installed.get("tasks"), Some(&ONE));
}

#[test]
fn k15_a_system_that_overrides_nothing_fails_closed() {
    use fs_kernel_os::kit::{FakePackageSystem, check_switching_defaults};
    let quiet = FakePackageSystem::new(PackageSystemName::parse("rpm").unwrap(), &[]);
    assert_eq!(
        check_switching_defaults(&quiet, &name("tasks"), &Agrees),
        Vec::<&str>::new()
    );
    // a kind that keeps versions answers differently, so the row is red for it (it must override the row's premise)
    let (_, keeps) = bench();
    keeps.0.lock().unwrap().kept = vec![ONE];
    assert_ne!(
        check_switching_defaults(&keeps, &name("tasks"), &Agrees),
        Vec::<&str>::new()
    );
}
