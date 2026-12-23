//! The fake places.
//!
//! Pattern: Test double - a standard layout under `/opt/fs` and `/home`, facts by path, a fake environment that a correct
//! implementation never reads.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use fs_kernel_types::contract_name::CheckedName;

use super::PlacesFixture;
use super::facts::{Inspected, Links, Owner, Writers};
use crate::{
    Anchor, PersonAnchors, PlaceRefusal, Places, ProgramOrigin, SessionPerson, SystemAnchors,
    TrustedProgram,
};

const ENV_DATA: &str = "XDG_DATA_HOME";

/// The fixture roots, as data, one place: absolute on every platform (a drive prefix is part of "absolute" on Windows).
const SYSTEM_ROOT: &str = if cfg!(windows) { r"C:\fs" } else { "/opt/fs" };
const HOME_ROOT: &str = if cfg!(windows) { r"C:\home" } else { "/home" };
const RUN_ROOT: &str = if cfg!(windows) {
    r"C:\run"
} else {
    "/run/user"
};
const TOOLS_ROOT: &str = if cfg!(windows) {
    r"C:\tools"
} else {
    "/usr/bin"
};
const OTHER_ROOT: &str = if cfg!(windows) { r"C:\tmp" } else { "/tmp" };

fn under(root: &str, parts: &[&str]) -> PathBuf {
    parts
        .iter()
        .fold(PathBuf::from(root), |path, part| path.join(part))
}

/// Pattern: Test double - a [`Places`] with a fixed layout.
pub struct FakePlaces {
    system: SystemAnchors,
    persons: BTreeMap<SessionPerson, PersonAnchors>,
    facts: BTreeMap<PathBuf, Inspected>,
    env: Mutex<BTreeMap<String, String>>,
    reads_environment: bool,
    lax: bool,
    forgets_owner: bool,
}

fn anchor(path: PathBuf) -> Anchor {
    Anchor::new(path).expect("a fixture anchor is absolute")
}

fn person(name: &str) -> SessionPerson {
    SessionPerson::parse(name).expect("a fixture person is valid")
}

impl FakePlaces {
    /// The standard layout: system under `/opt/fs`, the persons `alice` and `bob` under `/home`.
    #[must_use]
    pub fn standard() -> Self {
        let home = |who: &str| PersonAnchors {
            data: anchor(under(HOME_ROOT, &[who, ".local", "share"])),
            runtime: anchor(under(RUN_ROOT, &[who])),
            config: anchor(under(HOME_ROOT, &[who, ".config"])),
            state: anchor(under(HOME_ROOT, &[who, ".local", "state"])),
        };
        let fact =
            |path: PathBuf, links, writers| (path.clone(), Inspected::new(path, links, writers));
        Self {
            system: SystemAnchors {
                starter: anchor(under(SYSTEM_ROOT, &["starter"])),
                modules: anchor(under(SYSTEM_ROOT, &["modules"])),
                programs: anchor(under(SYSTEM_ROOT, &["programs"])),
                share: anchor(under(SYSTEM_ROOT, &["share"])),
                tools: vec![anchor(PathBuf::from(TOOLS_ROOT))],
                elevatable: vec![Self::tool_path("good")],
            },
            persons: [("alice", home("alice")), ("bob", home("bob"))]
                .into_iter()
                .map(|(who, anchors)| (person(who), anchors))
                .collect(),
            facts: [
                fact(Self::program_path("good"), Links::None, Writers::OwnerOnly),
                fact(Self::outside_path(), Links::None, Writers::OwnerOnly),
                fact(
                    Self::program_path("linked"),
                    Links::OnTheWay,
                    Writers::OwnerOnly,
                ),
                fact(Self::program_path("open"), Links::None, Writers::Others),
                // the tools of the system: the good one is root's; the others each break one rule
                (
                    Self::tool_path("good"),
                    Inspected::new(Self::tool_path("good"), Links::None, Writers::OwnerOnly)
                        .owned_by(Owner::Root),
                ),
                (
                    Self::tool_path("user-owned"),
                    Inspected::new(
                        Self::tool_path("user-owned"),
                        Links::None,
                        Writers::OwnerOnly,
                    )
                    .owned_by(Owner::Other),
                ),
                (
                    Self::tool_path("open"),
                    Inspected::new(Self::tool_path("open"), Links::None, Writers::Others)
                        .owned_by(Owner::Root),
                ),
                (
                    Self::tool_path("linked"),
                    Inspected::new(
                        Self::tool_path("linked"),
                        Links::OnTheWay,
                        Writers::OwnerOnly,
                    )
                    .owned_by(Owner::Root),
                ),
                (
                    Self::outside_tool_path(),
                    Inspected::new(Self::outside_tool_path(), Links::None, Writers::OwnerOnly)
                        .owned_by(Owner::Root),
                ),
            ]
            .into_iter()
            .collect(),
            env: Mutex::new(BTreeMap::new()),
            reads_environment: false,
            lax: false,
            forgets_owner: false,
        }
    }

    /// A program of the fixture below the programs anchor (`good`, `linked`, `open`).
    #[must_use]
    pub fn program_path(name: &str) -> PathBuf {
        under(SYSTEM_ROOT, &["programs", name])
    }

    /// A tool of the fixture below the tools anchor (`good`, `user-owned`, `open`, `linked`).
    #[must_use]
    pub fn tool_path(name: &str) -> PathBuf {
        under(TOOLS_ROOT, &[name])
    }

    /// A root-owned tool outside every tools place.
    #[must_use]
    pub fn outside_tool_path() -> PathBuf {
        under(OTHER_ROOT, &["a-tool"])
    }

    /// The MUTANT the row K17 must catch: `system_tool` forgets to ask who owns the tool.
    #[must_use]
    pub fn forgetting_the_owner(mut self) -> Self {
        self.forgets_owner = true;
        self
    }

    /// A program outside every system place.
    #[must_use]
    pub fn outside_path() -> PathBuf {
        under(OTHER_ROOT, &["outside"])
    }

    /// A path that climbs out of the programs anchor with `..`.
    #[must_use]
    pub fn climbing_path() -> PathBuf {
        Self::program_path("..")
            .join("..")
            .join("..")
            .join("bin")
            .join("sh")
    }

    /// The MUTANT the row K6 must catch: the data anchor of a person is read from `XDG_DATA_HOME`.
    #[must_use]
    pub fn reading_the_environment(mut self) -> Self {
        self.reads_environment = true;
        self
    }

    /// The MUTANT the row K5 must catch: `trusted` forgets to ask who may write.
    #[must_use]
    pub fn lax(mut self) -> Self {
        self.lax = true;
        self
    }

    /// The MUTANT of row K6: the two persons share a data anchor.
    #[must_use]
    pub fn with_shared_data(mut self) -> Self {
        let shared = anchor(under(HOME_ROOT, &["shared", ".local", "share"]));
        for anchors in self.persons.values_mut() {
            anchors.data = shared.clone();
        }
        self
    }
}

impl Places for FakePlaces {
    fn system(&self) -> &SystemAnchors {
        &self.system
    }

    fn person(&self, who: &SessionPerson) -> Result<PersonAnchors, PlaceRefusal> {
        let mut anchors = self
            .persons
            .get(who)
            .cloned()
            .ok_or(PlaceRefusal::Unreadable)?;
        if self.reads_environment {
            let env = self.env.lock().expect("the fake environment");
            if let Some(path) = env.get(ENV_DATA) {
                anchors.data = Anchor::new(path.as_str())?;
            }
        }
        Ok(anchors)
    }
}

impl FakePlaces {
    fn inspect(&self, path: &Path) -> Result<Inspected, PlaceRefusal> {
        self.facts
            .get(path)
            .cloned()
            .ok_or(PlaceRefusal::Unreadable)
    }

    /// The program of ours a FAKE file system proves (the rule of the kernel's `trust_program` over the fake facts; the real rule is
    /// proved over real files in the tests of this crate). `lax` is the mutant that skips the rules.
    ///
    /// # Errors
    /// The first rule that does not hold.
    pub fn mint_ours(&self, path: &Path) -> Result<TrustedProgram, PlaceRefusal> {
        if !path.is_absolute() {
            return Err(PlaceRefusal::NotAbsolute);
        }
        let facts = self.inspect(path)?;
        if self.lax {
            return if facts.is_below(self.system.runnable()) {
                Ok(TrustedProgram::made_up_for_kit(
                    path.to_path_buf(),
                    ProgramOrigin::Ours,
                ))
            } else {
                Err(PlaceRefusal::Outside)
            };
        }
        if facts.links() == Links::OnTheWay {
            return Err(PlaceRefusal::LinkOnTheWay);
        }
        if !facts.is_below(self.system.runnable()) {
            return Err(PlaceRefusal::Outside);
        }
        if facts.writers() == Writers::Others {
            return Err(PlaceRefusal::WritableByOthers);
        }
        Ok(TrustedProgram::made_up_for_kit(
            facts.real().to_path_buf(),
            ProgramOrigin::Ours,
        ))
    }

    /// The system tool a FAKE file system proves (as `mint_ours`; `forgets_owner` is the mutant that skips the owner rule).
    ///
    /// # Errors
    /// The first rule that does not hold.
    pub fn mint_tool(&self, path: &Path) -> Result<TrustedProgram, PlaceRefusal> {
        if !path.is_absolute() {
            return Err(PlaceRefusal::NotAbsolute);
        }
        let facts = self.inspect(path)?;
        if facts.links() == Links::OnTheWay {
            return Err(PlaceRefusal::LinkOnTheWay);
        }
        if !facts.is_below_tools(&self.system.tools) {
            return Err(PlaceRefusal::Outside);
        }
        if facts.writers() == Writers::Others {
            return Err(PlaceRefusal::WritableByOthers);
        }
        if facts.owner() != Owner::Root && !self.forgets_owner {
            return Err(PlaceRefusal::NotOwnedByRoot);
        }
        Ok(TrustedProgram::made_up_for_kit(
            facts.real().to_path_buf(),
            ProgramOrigin::SystemTool,
        ))
    }
}

impl PlacesFixture for FakePlaces {
    fn places(&self) -> &dyn Places {
        self
    }

    fn floors(&self) -> Vec<Anchor> {
        vec![anchor(PathBuf::from(SYSTEM_ROOT))]
    }

    fn persons(&self) -> (SessionPerson, SessionPerson) {
        (person("alice"), person("bob"))
    }

    fn trusted(&self, path: &Path) -> Result<TrustedProgram, PlaceRefusal> {
        self.mint_ours(path)
    }

    fn system_tool(&self, path: &Path) -> Result<TrustedProgram, PlaceRefusal> {
        self.mint_tool(path)
    }

    fn poison_environment(&self) {
        self.env.lock().expect("the fake environment").insert(
            ENV_DATA.to_owned(),
            under(OTHER_ROOT, &["evil"]).to_string_lossy().into_owned(),
        );
    }

    fn good(&self) -> PathBuf {
        Self::program_path("good")
    }

    fn outside(&self) -> PathBuf {
        Self::outside_path()
    }

    fn linked(&self) -> PathBuf {
        Self::program_path("linked")
    }

    fn writable(&self) -> PathBuf {
        Self::program_path("open")
    }

    fn tool_good(&self) -> PathBuf {
        Self::tool_path("good")
    }

    fn tool_outside(&self) -> PathBuf {
        Self::outside_tool_path()
    }

    fn tool_linked(&self) -> PathBuf {
        Self::tool_path("linked")
    }

    fn tool_writable(&self) -> PathBuf {
        Self::tool_path("open")
    }

    fn tool_user_owned(&self) -> PathBuf {
        Self::tool_path("user-owned")
    }
}
