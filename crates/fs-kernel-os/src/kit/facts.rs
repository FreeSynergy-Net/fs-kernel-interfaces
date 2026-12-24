//! The facts a FAKE file system has about a path (kit only: the real facts are read by the kernel from the real files).
//!
//! Pattern: Value Object - the facts of a fake path (links, owner, writers) that the fake places hold and the kit rows read.

use std::path::PathBuf;

use crate::Anchor;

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
    /// Whether a link lies on the way.
    #[must_use]
    pub fn links(&self) -> Links {
        self.links
    }

    /// Who may write.
    #[must_use]
    pub fn writers(&self) -> Writers {
        self.writers
    }

    /// The owner.
    #[must_use]
    pub fn owner(&self) -> Owner {
        self.owner
    }

    /// The resolved place.
    #[must_use]
    pub fn real(&self) -> &std::path::Path {
        &self.real
    }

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
