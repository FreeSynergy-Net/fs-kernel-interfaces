//! Pattern: Value object (Newtype) + Strategy – the version of a release as its publisher wrote it, and the one
//! question "which is newer" behind [`VersionOrder`].
//!
//! Why two types: [`Version`] is the strict scheme of OUR packages (`1.2.3`, `1.2.3-rc.2`). A catalog also offers
//! things whose publisher counts differently (a mirrored server: `26.11_6`); such a version must be carried as it is,
//! never bent into ours and never dropped. So offers, cells and declarations carry a [`Release`]; whoever needs the
//! strict form asks [`Release::strict`].

use std::cmp::Ordering;

use crate::registry::Keyed;
use fs_kernel_os::Version;

/// A version as text: 1 to 64 of `A-Z a-z 0-9 . _ ~ + -`, starting with a letter or digit, so it is safe in a file
/// name. Equal means the same text. It has NO order of its own: which of two is newer is a rule of the standard the
/// catalog follows, asked of a [`VersionOrder`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Release(String);

impl Release {
    /// Takes the text; `None` when it is not a plain version text.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let text = text.trim();
        let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '~' | '+' | '-');
        let ok = !text.is_empty()
            && text.len() <= 64
            && text.chars().all(plain)
            && text.starts_with(|c: char| c.is_ascii_alphanumeric());
        ok.then(|| Self(text.to_owned()))
    }

    /// The text as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The strict form, when this is a version in the scheme of our own packages.
    #[must_use]
    pub fn strict(&self) -> Option<Version> {
        Version::parse(&self.0)
    }
}

impl From<Version> for Release {
    fn from(version: Version) -> Self {
        Self(version.to_string())
    }
}

impl std::fmt::Display for Release {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Strategy - Says which of two releases is newer, by the rules of ONE standard. [`Keyed::key`] names the standard
/// (`appstream`: the version comparison of the `AppStream` specification). The object lives with the adapter of that
/// standard, not here; a catalog names the order it follows, and nobody compares version texts by hand.
pub trait VersionOrder: Keyed + Send + Sync {
    /// `Less` when `a` is older than `b`. Total: any two releases can be compared, and two equal texts are `Equal`.
    fn compare(&self, a: &Release, b: &Release) -> Ordering;

    /// The same question for a caller that must not act on a guess: `None` when this order cannot tell which of the
    /// two is newer (a text it does not understand). [`Requirement::met_by`](super::Requirement::met_by) asks this
    /// and takes `None` as "not fulfilled". The default believes [`VersionOrder::compare`]; an order whose `compare`
    /// falls back to something (text order, "equal") for texts it cannot read overrides this and says `None` there.
    /// The conformance rules (`run_order`) are handed the texts an order cannot read and turn red when it places one.
    fn place(&self, a: &Release, b: &Release) -> Option<Ordering> {
        Some(self.compare(a, b))
    }
}
