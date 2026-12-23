//! Where things live, and which programs are trusted.
//!
//! Pattern: Value Object + Specification - the ONE places object of the family (risk R3 of the contract): the anchors, and
//! the check that makes a path a [`TrustedProgram`]. The implementor reads the FACTS of a path ([`Places::inspect`]); the
//! rule over the facts is written once, here, in [`Places::trusted`].

use std::path::{Path, PathBuf};

use crate::{
    Anchor, PersonAnchors, PlaceRefusal, ProgramOrigin, SessionPerson, SystemAnchors,
    TrustedProgram,
};

/// Pattern: Value Object - whether a link lies on the way to a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Links {
    /// No link on the way.
    None,
    /// At least one link.
    OnTheWay,
}

/// Pattern: Value Object - who may write to a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Writers {
    /// Only the owner (and the system).
    OwnerOnly,
    /// Others too.
    Others,
}

/// Pattern: Value Object - who owns a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    /// The system's administrator (root, or the administrators group of the family).
    Root,
    /// Anybody else, or not found out: never counts as root.
    Other,
}

/// Pattern: Value Object - what the OS says about a path: where it really is, and the facts the trust rules need.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inspected {
    real: PathBuf,
    links: Links,
    writers: Writers,
    owner: Owner,
}

impl Inspected {
    /// The facts of a path whose resolved place is `real`. Its owner is [`Owner::Other`] until [`Inspected::owned_by`] says so.
    #[must_use]
    pub fn new(real: PathBuf, links: Links, writers: Writers) -> Self {
        Self {
            real,
            links,
            writers,
            owner: Owner::Other,
        }
    }

    /// The same facts with the owner the OS named.
    #[must_use]
    pub fn owned_by(mut self, owner: Owner) -> Self {
        self.owner = owner;
        self
    }
}

impl Inspected {
    /// Whether the real place lies below one of `anchors`.
    #[must_use]
    pub fn is_below(&self, anchors: [&Anchor; 3]) -> bool {
        anchors.iter().any(|anchor| anchor.holds(&self.real))
    }

    /// Whether the real place lies below one of the tool anchors.
    #[must_use]
    pub fn is_below_tools(&self, anchors: &[Anchor]) -> bool {
        anchors.iter().any(|anchor| anchor.holds(&self.real))
    }
}

/// Pattern: Specification - the places of one family. System paths are security floors; the per-person ones come from the
/// OS's own API, never from an environment variable.
pub trait Places: Send + Sync {
    /// The system anchors (floors).
    fn system(&self) -> &SystemAnchors;

    /// The anchors of `person`.
    ///
    /// # Errors
    /// The OS cannot name them: never guessed.
    fn person(&self, person: &SessionPerson) -> Result<PersonAnchors, PlaceRefusal>;

    /// What the OS says about `path`.
    ///
    /// # Errors
    /// [`PlaceRefusal::Unreadable`]: the facts cannot be read.
    fn inspect(&self, path: &Path) -> Result<Inspected, PlaceRefusal>;

    /// Proves `path` to be a program that may be started or elevated: absolute, below a system place that may run
    /// programs, no link on the way, not writable by others. DO NOT OVERRIDE: the kit row `K5` runs over every
    /// implementor and a weaker rule is red.
    ///
    /// # Errors
    /// The first rule that does not hold, as a [`PlaceRefusal`].
    fn trusted(&self, path: &Path) -> Result<TrustedProgram, PlaceRefusal> {
        if !path.is_absolute() {
            return Err(PlaceRefusal::NotAbsolute);
        }
        let facts = self.inspect(path)?;
        if facts.links == Links::OnTheWay {
            return Err(PlaceRefusal::LinkOnTheWay);
        }
        if !facts.is_below(self.system().runnable()) {
            return Err(PlaceRefusal::Outside);
        }
        if facts.writers == Writers::Others {
            return Err(PlaceRefusal::WritableByOthers);
        }
        Ok(TrustedProgram::new(facts.real, ProgramOrigin::Ours))
    }

    /// Proves `path` to be a tool of the SYSTEM that may be elevated: absolute, below a tools place of the family
    /// ([`SystemAnchors::tools`], data of the family, never a PATH search or an environment variable), no link on the way, not
    /// writable by others (the file or any parent), and OWNED BY ROOT. The path is a constant of the package kind that asks, never
    /// a value from argv, a config, a catalog or the network. The program it returns is a [`ProgramOrigin::SystemTool`]:
    /// `Processes::start` refuses it. DO NOT OVERRIDE: the kit row `K17` runs over every implementor and a weaker rule is red.
    ///
    /// # Errors
    /// The first rule that does not hold, as a [`PlaceRefusal`].
    fn system_tool(&self, path: &Path) -> Result<TrustedProgram, PlaceRefusal> {
        if !path.is_absolute() {
            return Err(PlaceRefusal::NotAbsolute);
        }
        let facts = self.inspect(path)?;
        if facts.links == Links::OnTheWay {
            return Err(PlaceRefusal::LinkOnTheWay);
        }
        if !facts.is_below_tools(&self.system().tools) {
            return Err(PlaceRefusal::Outside);
        }
        if facts.writers == Writers::Others {
            return Err(PlaceRefusal::WritableByOthers);
        }
        if facts.owner != Owner::Root {
            return Err(PlaceRefusal::NotOwnedByRoot);
        }
        Ok(TrustedProgram::new(facts.real, ProgramOrigin::SystemTool))
    }
}
