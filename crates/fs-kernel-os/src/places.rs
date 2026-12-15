//! Where things live, and which programs are trusted.
//!
//! Pattern: Value Object + Specification - the ONE places object of the family (risk R3 of the contract): the anchors, and
//! the check that makes a path a [`TrustedProgram`]. The implementor reads the FACTS of a path ([`Places::inspect`]); the
//! rule over the facts is written once, here, in [`Places::trusted`].

use std::path::{Path, PathBuf};

use crate::{Anchor, PersonAnchors, PlaceRefusal, SessionPerson, SystemAnchors, TrustedProgram};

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

/// Pattern: Value Object - what the OS says about a path: where it really is, and the two facts the trust rule needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inspected {
    real: PathBuf,
    links: Links,
    writers: Writers,
}

impl Inspected {
    /// The facts of a path whose resolved place is `real`.
    #[must_use]
    pub fn new(real: PathBuf, links: Links, writers: Writers) -> Self {
        Self {
            real,
            links,
            writers,
        }
    }
}

impl Inspected {
    /// Whether the real place lies below one of `anchors`.
    #[must_use]
    pub fn is_below(&self, anchors: [&Anchor; 3]) -> bool {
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
        Ok(TrustedProgram::new(facts.real))
    }
}
