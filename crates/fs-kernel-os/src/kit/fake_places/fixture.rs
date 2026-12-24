//! The mints and the fixture view of the fake places.
//!
//! Pattern: Test double - what the fake file system proves from its facts by path (`mint_ours`, `mint_tool`, with the mutant `lax`) and the
//! fixture the conformance rows ask for.

use std::path::{Path, PathBuf};

use super::{ENV_DATA, FakePlaces, OTHER_ROOT, PlacesFixture, SYSTEM_ROOT, anchor, person, under};
use crate::kit::facts::{Inspected, Links, Owner, Writers};
use crate::{Anchor, PlaceRefusal, Places, ProgramOrigin, SessionPerson, TrustedProgram};

impl FakePlaces {
    pub(super) fn inspect(&self, path: &Path) -> Result<Inspected, PlaceRefusal> {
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
