//! Pattern: Value Object – one other package an offer needs, as the catalog's standard states it (`AppStream`
//! `<requires><id version="…" compare="…">`). It answers ONE question itself: does this installed release fulfil me?
//! Deviation: none.
//!
//! Fail closed: when the catalog's [`VersionOrder`] cannot place the installed release against the required one, the
//! answer is NO for every comparison, `ne` included. Nobody installs past a requirement that could not be checked.
//!
//! Not carried here: `<recommends>` and `<supports>` (never counted as requirements), the items that ask the machine
//! (`kernel`, `memory` ...; those are questions to the host's facts), and capabilities (what a module offers as
//! functions). Which release to pick and in which order is the job of the install flow, not of this value.

use std::cmp::Ordering;

use fs_kernel_os::PackageName;

use super::{Release, VersionOrder};

/// The six comparisons of the standard. Closed by the standard and read in ONE place ([`Compare::holds`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Compare {
    /// `eq`: exactly this release.
    Eq,
    /// `ne`: any release but this one.
    Ne,
    /// `lt`: older.
    Lt,
    /// `gt`: newer.
    Gt,
    /// `le`: this one or older.
    Le,
    /// `ge`: this one or newer. What the standard means when a version is given without `compare`.
    Ge,
}

impl Compare {
    /// The comparison a version without a `compare` word means in the standard.
    pub const DEFAULT: Self = Self::Ge;

    /// Reads the word of the standard (`eq ne lt gt le ge`); `None` for any other word. A reader that meets `None`
    /// cannot carry the requirement and reports the entry, it never guesses.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        Some(match word {
            "eq" => Self::Eq,
            "ne" => Self::Ne,
            "lt" => Self::Lt,
            "gt" => Self::Gt,
            "le" => Self::Le,
            "ge" => Self::Ge,
            _ => return None,
        })
    }

    /// The word of the standard.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Eq => "eq",
            Self::Ne => "ne",
            Self::Lt => "lt",
            Self::Gt => "gt",
            Self::Le => "le",
            Self::Ge => "ge",
        }
    }

    /// Whether an installed release that stands `installed_to_required` to the required one fulfils the comparison.
    #[must_use]
    pub const fn holds(self, installed_to_required: Ordering) -> bool {
        matches!(
            (self, installed_to_required),
            (Self::Eq | Self::Le | Self::Ge, Ordering::Equal)
                | (Self::Ne | Self::Lt | Self::Le, Ordering::Less)
                | (Self::Ne | Self::Gt | Self::Ge, Ordering::Greater)
        )
    }
}

/// One other package this offer needs.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Requirement {
    /// The package that is needed.
    pub name: PackageName,
    /// Which releases of it; `None` = any release.
    pub release: Option<(Compare, Release)>,
}

impl Requirement {
    /// Any release of `name`.
    #[must_use]
    pub fn any(name: PackageName) -> Self {
        Self {
            name,
            release: None,
        }
    }

    /// The releases of `name` that stand `compare` to `release`.
    #[must_use]
    pub fn of(name: PackageName, compare: Compare, release: Release) -> Self {
        Self {
            name,
            release: Some((compare, release)),
        }
    }

    /// Whether an installed release of [`Requirement::name`] fulfils it, in the order the catalog follows. The caller
    /// has already found that the package is installed; this only looks at the release.
    ///
    /// `false` when the order cannot place the two releases ([`VersionOrder::place`] is `None`): for all six
    /// comparisons. A requirement without a release is fulfilled by every installed release.
    #[must_use]
    pub fn met_by(&self, installed: &Release, order: &dyn VersionOrder) -> bool {
        match &self.release {
            None => true,
            Some((compare, required)) => order
                .place(installed, required)
                .is_some_and(|placed| compare.holds(placed)),
        }
    }
}
