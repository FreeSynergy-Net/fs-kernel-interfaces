//! Pattern: Value Object (the declaration of a package) + Specification ([`Declared`]: "do you handle what was found?").
//! One declaration per format or service, written by the package and carried unchanged by the catalog.

use crate::{Ending, Finding, KindKey, MediaType, Openness};

/// One format a package handles, as the package declares it.
///
/// The declaration says what the package CAN do. Whether a closed format may be written at all is a policy of the
/// catalog (data, changeable by the person who runs it), not a rule in this value.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FormatSpec {
    /// The format, by its media type.
    pub media_type: MediaType,
    /// The endings its files carry, for detection and file dialogs.
    pub endings: Vec<Ending>,
    /// The package reads this format into our model.
    pub reads: bool,
    /// The package writes our model in this format.
    pub writes: bool,
    /// The kinds it fills or writes from.
    pub shapes: Vec<KindKey>,
    /// The standard, by name (`ODF 1.3 (ISO/IEC 26300)`).
    pub standard: String,
    /// Open or closed.
    pub open: Openness,
    /// Why it is classed so, one line.
    pub open_reason: String,
    /// What the format cannot carry of our model (or the package of the format), one line each - said BEFORE an import
    /// or export, not found out after.
    pub loses: Vec<String>,
}

impl FormatSpec {
    /// A format that is declared closed and does nothing yet; the reader fills the rest.
    #[must_use]
    pub fn new(media_type: MediaType) -> Self {
        Self {
            media_type,
            endings: Vec::new(),
            reads: false,
            writes: false,
            shapes: Vec::new(),
            standard: String::new(),
            open: Openness::Closed,
            open_reason: String::new(),
            loses: Vec::new(),
        }
    }

    /// What is wrong with the declaration itself; empty = it can be carried.
    #[must_use]
    pub fn faults(&self) -> Vec<SpecFault> {
        let mut faults = Vec::new();
        if !self.reads && !self.writes {
            faults.push(SpecFault::NoDirection);
        }
        if self.shapes.is_empty() {
            faults.push(SpecFault::NoShape);
        }
        if self.open.is_open() && self.open_reason.trim().is_empty() {
            faults.push(SpecFault::OpenWithoutReason);
        }
        faults
    }
}

/// A host name or a pattern for hosts: `api.example.org`, or `*.example.org` for every host below `example.org` (not
/// `example.org` itself). The star stands only as the whole first label and at least two labels follow it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HostPattern(String);

impl HostPattern {
    /// Reads a pattern; upper case is folded. `None` for an empty text, a star anywhere but as the first label, fewer
    /// than two labels after the star, an empty label, or a character other than letters, digits and `-` in a label.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let text = text.trim().to_ascii_lowercase();
        let rest = text.strip_prefix("*.").unwrap_or(&text);
        let labels: Vec<&str> = rest.split('.').collect();
        let label = |l: &&str| {
            !l.is_empty()
                && l.len() <= 63
                && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                && !l.starts_with('-')
                && !l.ends_with('-')
        };
        let enough = if text.starts_with("*.") {
            labels.len() >= 2
        } else {
            true
        };
        (text.len() <= 253 && enough && labels.iter().all(label)).then_some(Self(text))
    }

    /// Whether `host` is the host or lies below the pattern. Compared label by label, never as a text ending
    /// (`*.example.org` does not match `evilexample.org`).
    #[must_use]
    pub fn matches(&self, host: &str) -> bool {
        let host = host.trim_end_matches('.').to_ascii_lowercase();
        match self.0.strip_prefix("*.") {
            None => host == self.0,
            Some(base) => host
                .strip_suffix(base)
                .and_then(|front| front.strip_suffix('.'))
                .is_some_and(|front| !front.is_empty()),
        }
    }

    /// The pattern as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A service without a standard that a connection package serves, as the package declares it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ServiceSpec {
    /// The hosts it serves. Empty for a service people host themselves: the host then comes from the person's
    /// account entry, and this declaration answers no finding by itself.
    pub hosts: Vec<HostPattern>,
    /// The kinds it fills or writes from.
    pub shapes: Vec<KindKey>,
    /// It reads from the service.
    pub reads: bool,
    /// It writes to the service.
    pub writes: bool,
    /// It needs an account of the person at the service.
    pub account: bool,
    /// Open or closed.
    pub open: Openness,
    /// Why it is classed so, one line.
    pub open_reason: String,
}

impl ServiceSpec {
    /// A service that is declared closed and does nothing yet; the reader fills the rest.
    #[must_use]
    pub fn new() -> Self {
        Self {
            hosts: Vec::new(),
            shapes: Vec::new(),
            reads: false,
            writes: false,
            account: false,
            open: Openness::Closed,
            open_reason: String::new(),
        }
    }

    /// What is wrong with the declaration itself; empty = it can be carried.
    #[must_use]
    pub fn faults(&self) -> Vec<SpecFault> {
        let mut faults = Vec::new();
        if !self.reads && !self.writes {
            faults.push(SpecFault::NoDirection);
        }
        if self.shapes.is_empty() {
            faults.push(SpecFault::NoShape);
        }
        if self.open.is_open() && self.open_reason.trim().is_empty() {
            faults.push(SpecFault::OpenWithoutReason);
        }
        faults
    }
}

impl Default for ServiceSpec {
    fn default() -> Self {
        Self::new()
    }
}

/// Why a declaration cannot be carried. A reader reports it; it never mends the declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SpecFault {
    /// It neither reads nor writes.
    NoDirection,
    /// It names no kind it fills.
    NoShape,
    /// It says "open" and gives no reason.
    OpenWithoutReason,
}

impl SpecFault {
    /// The code for messages and reports.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::NoDirection => "format-spec-no-direction",
            Self::NoShape => "format-spec-no-shape",
            Self::OpenWithoutReason => "format-spec-open-without-reason",
        }
    }
}

/// Pattern: Specification – a declaration says whether it handles what was found. The resolver asks every
/// declaration, installed or in the catalog, the same question; a new way of matching is a new implementing type.
pub trait Declared {
    /// Whether this declaration handles the thing the finding describes.
    fn answers(&self, finding: &Finding) -> bool;
}

impl Declared for FormatSpec {
    /// By media type, and only by a candidate that COUNTS ([`Finding::counting`]): a claim that the bytes contradict
    /// opens nothing.
    fn answers(&self, finding: &Finding) -> bool {
        finding.counting().any(|c| c.media_type == self.media_type)
    }
}

impl Declared for ServiceSpec {
    /// By host.
    fn answers(&self, finding: &Finding) -> bool {
        finding
            .host
            .as_deref()
            .is_some_and(|host| self.hosts.iter().any(|p| p.matches(host)))
    }
}
