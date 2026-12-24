//! Pattern: Test double - a pretended package system (`Pretend`) over a shared `World`, with the privilege that always agrees, for the rows of `Native`.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::Path;
use std::sync::{Arc, Mutex};

use fs_kernel_os::{
    ElevatedRun, Ended, Native, Order, OsRefusal, PackageName, PackageSystem, PackageSystemName,
    Prepared, Presence, Privilege, RootRun, Together, Version,
};
use fs_kernel_registry::Keyed;
use fs_kernel_signing::{
    Digest, Fingerprint, Purpose, Staged, Verified, Verifier, VerifyError, VerifyRequest,
};
use fs_kernel_types::contract_name::CheckedName;

/// The host's privilege: the person always agrees; nothing runs (the pretended kinds never use their handle).
pub struct Agrees;
impl Privilege for Agrees {
    fn ask(&self, _run: &ElevatedRun) -> Result<fs_kernel_os::Finished, OsRefusal> {
        Ok(fs_kernel_os::Finished::silent(Ended::Succeeded))
    }
}

pub const ONE: Version = Version::new(1, 0, 0);
pub const TWO: Version = Version::new(2, 0, 0);

pub struct Signer;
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
pub fn staged(text: &str) -> Staged {
    let digest = Digest::of(text.as_bytes());
    let purpose = Purpose::parse("package").expect("a purpose");
    let proof = Signer
        .verify(&VerifyRequest::new(Path::new("test"), &digest, &purpose))
        .expect("the test signer vouches");
    Staged::new(proof, text.as_bytes().to_vec()).expect("the hash of these bytes")
}

pub fn name(text: &str) -> PackageName {
    PackageName::new(text).expect("a name")
}

/// Where an install that says it went well lands.
#[derive(Clone, Copy, Default)]
pub enum Lands {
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
pub struct World {
    pub installed: BTreeMap<String, Version>,
    /// This many installs go well, the one after fails.
    pub fail_after: Option<usize>,
    /// The system installs several files in one run.
    pub at_once: bool,
    pub together_runs: usize,
    /// The next install fails and changes nothing.
    pub fail: bool,
    /// A failing install leaves this behind.
    pub half: Option<Version>,
    /// Where an install that says it went well lands.
    pub lands: Lands,
    pub mute: bool,
    pub installs: usize,
    pub removes: usize,
    pub waiting: usize,
    /// The older versions the pretended system keeps beside the active one.
    pub kept: Vec<Version>,
    pub downgrades: usize,
    /// The MUTANT: a prepared file stays after the drop.
    pub leaky: bool,
}

impl World {
    pub fn switch(&mut self, name: &str, version: Option<Version>) -> Result<(), OsRefusal> {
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
pub struct Pretend(pub Arc<Mutex<World>>);

pub struct File<'a> {
    pub of: &'a Pretend,
    pub text: String,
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

pub fn bench() -> (Native<Pretend>, Pretend) {
    let system = Pretend(Arc::new(Mutex::new(World::default())));
    (Native::new(system.clone()), system)
}

pub fn at(version: Version) -> Presence {
    Presence::present(&version.to_string())
}

pub fn place(native: &Native<Pretend>, file: &str, version: Version) -> Result<(), OsRefusal> {
    let bytes = staged(file);
    let tasks = name("tasks");
    native.place(&Order::new(&tasks, version, &bytes, ""), &Agrees)
}
