//! The three honest answers and what they carry.
//!
//! Pattern: Value Objects; `Answer` is a closed set (the user's three answers), `Reason` a growing word.

use fs_kernel_formats::{Finding, KindKey};

use crate::software::PackageName;

use super::RawKind;

/// One installed way to open the thing: a package and one kind it fills. The host joins it with the Forms its catalog
/// lists for that kind; no program registers itself as an opener.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Opener {
    /// The installed package.
    pub package: PackageName,
    /// The kind it fills (or writes from).
    pub shape: KindKey,
    /// True unless THIS machine can seal the package's process ([`Here::sealed`]). Shown before the person opens.
    pub runs_unsealed: bool,
}

/// One package that would open the thing after ONE step: loading it. Never the whole list of the catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Load {
    /// The package to hand to `package.install`.
    pub package: PackageName,
    /// True unless this machine can seal it once it is installed.
    pub runs_unsealed: bool,
}

/// What we found out about a thing we cannot open (yet) - said to the person instead of a bare "no".
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Known {
    /// Every answer of the sniffers and probes.
    pub finding: Finding,
    /// The name or a claim says something else than the bytes: the person is told, the weaker word was not used.
    pub disagrees: bool,
    /// How it can be looked at raw, when the host has its head. `None`: no raw view is offered.
    pub raw: Option<RawKind>,
}

impl Known {
    /// With the raw view the host can offer for the head it has read.
    #[must_use]
    pub fn with_raw(mut self, raw: RawKind) -> Self {
        self.raw = Some(raw);
        self
    }
}

/// Why nobody opens it. A key with a text in the translations; the set can grow, so it is a word and no enum.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Reason(String);

impl Reason {
    /// Nothing says what the thing is.
    pub const UNKNOWN_TYPE: &'static str = "open.nobody.unknown-type";
    /// The type is known, no package in any source handles it in the wanted direction.
    pub const NO_PACKAGE: &'static str = "open.nobody.no-package";
    /// A package exists, but not for this machine.
    pub const NOT_FOR_THIS_MACHINE: &'static str = "open.nobody.not-for-this-machine";
    /// Writing was asked, the format is closed, and the policy of this installation does not write closed formats.
    pub const CLOSED_WRITE: &'static str = "open.nobody.closed-write";
    /// At least one source could not be asked: this is "could not ask", never "nobody has it".
    pub const COULD_NOT_ASK: &'static str = "open.nobody.could-not-ask";

    /// A reason by its key.
    #[must_use]
    pub fn new(key: &str) -> Self {
        Self(key.to_owned())
    }

    /// The key.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.0
    }
}

/// The three honest answers. Closed (the user's three) and read in one place by the Form that shows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Installed: it opens now. Several: the person picks, the choice is a setting. Never empty.
    Opens {
        /// The installed ways.
        with: Vec<Opener>,
        /// What we found out. It is said HERE too: when a name or a claim disagrees with the bytes and a package for
        /// what the bytes are is installed, the thing opens - as something else than its name says - and the person
        /// is told before it does.
        known: Known,
    },
    /// ONE step away: after loading one of these packages it opens. Never empty; nothing is installed by asking.
    Loadable {
        /// Exactly the packages that match, for this machine.
        packages: Vec<Load>,
        /// What we found out.
        known: Known,
    },
    /// Nobody opens it, with the reason and what we found out.
    Nobody {
        /// Why.
        reason: Reason,
        /// What we found out.
        known: Known,
    },
}
