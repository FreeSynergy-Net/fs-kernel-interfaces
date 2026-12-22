//! The words of a sheet header as checked objects: parsed ONCE at the edge, then read as written.
//!
//! Pattern: Value Object (parse, don't validate; no `Default`, there is no empty name).
//!
//! These are local checked names because fs-types has no module name, contract name, version or digest yet; a card in CHECKLIST moves them to fs-types. `StandardName` of fs-types is used where it exists.

use std::fmt;

/// Why a word is no such name; says the KIND of the mistake, never the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mistake {
    Empty,
    TooLong,
    Character,
}

fn checked(
    text: &str,
    max: usize,
    first: fn(u8) -> bool,
    inside: fn(u8) -> bool,
) -> Result<(), Mistake> {
    let Some(head) = text.bytes().next() else {
        return Err(Mistake::Empty);
    };
    if text.len() > max {
        return Err(Mistake::TooLong);
    }
    if !first(head) || !text.bytes().all(inside) {
        return Err(Mistake::Character);
    }
    Ok(())
}

fn lower(b: u8) -> bool {
    b.is_ascii_lowercase()
}
fn kebab(b: u8) -> bool {
    b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'
}
fn snake(b: u8) -> bool {
    kebab(b) || b == b'_'
}
fn digest_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b':' | b'+' | b'/' | b'=' | b'.')
}
fn any_start(b: u8) -> bool {
    b.is_ascii_alphanumeric()
}

macro_rules! sheet_name {
    ($(#[$doc:meta])* $name:ident, $max:expr, $first:expr, $inside:expr) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            /// Reads `text` once.
            ///
            /// # Errors
            /// The text is empty, too long or has a character the name does not allow.
            pub(crate) fn parse(text: &str) -> Result<Self, Mistake> {
                checked(text, $max, $first, $inside)?;
                Ok(Self(text.to_owned()))
            }

            /// The name as written.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

sheet_name!(
    /// The host name of a module (`planning`): `[a-z][a-z0-9-]*`, at most 64 bytes.
    ModuleName,
    64,
    lower,
    kebab
);
sheet_name!(
    /// The contract a module serves (`recipe`, `module_v1`): `[a-z][a-z0-9_-]*`, at most 64 bytes.
    ContractName,
    64,
    lower,
    snake
);
sheet_name!(
    /// The NAME of a rights rule (`owner-only`): `[a-z][a-z0-9-]*`, at most 64 bytes.
    RightsName,
    64,
    lower,
    kebab
);
sheet_name!(
    /// The digest of a pinned catalog (`sha256-...`): letters, digits and `-_:+/=.`, at most 128 bytes.
    Digest,
    128,
    any_start,
    digest_char
);
sheet_name!(
    /// The label of a kind (the name of a text object, or the lower-cased kind name): one line without control characters, at most 128 bytes.
    KindLabel,
    128,
    printable,
    printable
);

fn printable(b: u8) -> bool {
    !b.is_ascii_control()
}

/// Pattern: Value Object - a plain version `major.minor.patch` (no pre-release).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Version {
    /// The major number.
    pub major: u32,
    /// The minor number.
    pub minor: u32,
    /// The patch number.
    pub patch: u32,
}

fn number(part: &str) -> Option<u32> {
    (!part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
        .then(|| part.parse().ok())
        .flatten()
}

impl Version {
    /// Reads `x.y.z` once.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.');
        let version = Self {
            major: number(parts.next()?)?,
            minor: number(parts.next()?)?,
            patch: number(parts.next()?)?,
        };
        parts.next().is_none().then_some(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Pattern: Value Object - the oldest object host that serves a sheet-only module: `>= x.y` or `>= x.y.z`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HostNeed {
    /// The major number.
    pub major: u32,
    /// The minor number.
    pub minor: u32,
    /// The patch number, when the line says one.
    pub patch: Option<u32>,
}

impl HostNeed {
    /// Reads the line once.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let mut parts = text.strip_prefix(">= ")?.split('.');
        let need = Self {
            major: number(parts.next()?)?,
            minor: number(parts.next()?)?,
            patch: match parts.next() {
                None => None,
                Some(p) => Some(number(p)?),
            },
        };
        parts.next().is_none().then_some(need)
    }
}

impl fmt::Display for HostNeed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.patch {
            Some(p) => write!(f, ">= {}.{}.{p}", self.major, self.minor),
            None => write!(f, ">= {}.{}", self.major, self.minor),
        }
    }
}

/// The refusal for a header word that is no such name; names the field, never the text.
pub(crate) fn name_problem(field: &str, why: Mistake) -> super::problem::SheetProblem {
    let what = match why {
        Mistake::Empty => "is empty",
        Mistake::TooLong => "is too long",
        Mistake::Character => "has a character the name does not allow",
    };
    super::problem::SheetProblem::new("sheet-name", format!("`{field}` {what}"))
}
