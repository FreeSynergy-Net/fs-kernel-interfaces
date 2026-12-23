//! Pattern: Value Object (the declaration of a package) + Specification ([`Declared`]: "do you handle what was found?").
//! One declaration per format or service, written by the package and carried unchanged by the catalog.

use crate::{
    Capability, Ending, FamilyKey, FeatureName, Finding, FormatNode, KindKey, NodeKey, Openness,
};
use fs_kernel_types::MediaType;

/// One format a package handles, as the package declares it.
///
/// The declaration says what the package CAN do. Whether a closed format may be written at all is a policy of the
/// catalog (data, changeable by the person who runs it), not a rule in this value.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FormatSpec {
    /// The format, by its media type.
    pub media_type: MediaType,
    /// The more general types a file of this format also IS, by the word of shared-mime-info (`sub-class-of`):
    /// Markdown is a `text/plain`, an ODF text is an `application/zip`. Every ancestor a sniffer may name from the
    /// bytes is listed (the list is not walked further). It lets a name or a claim count when the bytes only prove the
    /// general type ([`Declared::answers`]); it never lets it count against bytes that prove something else.
    pub sub_class_of: Vec<MediaType>,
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
    /// The features inside the format this package can read beside the plain format (for glTF: the extensions it may find in
    /// `extensionsRequired`). A file that REQUIRES a feature not listed here is not this package's to read; the catalog picks
    /// the package that lists all of them, and none matching means the file is refused, never read wrong.
    pub reads_features: Vec<FeatureName>,
    /// The families of the format graph this format hangs under (`picture`, `text`, `package`): at least one for the format to attach.
    /// A family of the directory, never one of ours: a name that is no family there is refused when the format attaches. Replaces
    /// `sub_class_of` (the first consumer's move deletes that field).
    pub families: Vec<FamilyKey>,
}

impl FormatSpec {
    /// A format that is declared closed and does nothing yet; the reader fills the rest.
    #[must_use]
    pub fn new(media_type: MediaType) -> Self {
        Self {
            media_type,
            sub_class_of: Vec::new(),
            endings: Vec::new(),
            reads: false,
            writes: false,
            shapes: Vec::new(),
            standard: String::new(),
            open: Openness::Closed,
            open_reason: String::new(),
            loses: Vec::new(),
            reads_features: Vec::new(),
            families: Vec::new(),
        }
    }

    /// The same declaration, also hanging under this family.
    #[must_use]
    pub fn under(mut self, family: FamilyKey) -> Self {
        if !self.families.contains(&family) {
            self.families.push(family);
        }
        self
    }

    /// This declaration as a node of the format graph under the key of the package that handles it. The claims are what the declaration
    /// says (`reads`, `writes`): claims, checked at use. With no family the node is refused when it attaches (`NoFamily`).
    #[must_use]
    pub fn to_node(&self, key: NodeKey) -> FormatNode {
        let mut claims = Vec::new();
        if self.reads {
            claims.push(Capability::Read);
        }
        if self.writes {
            claims.push(Capability::Write);
        }
        FormatNode::new(key, self.families.clone())
            .with_media_types(vec![self.media_type.clone()])
            .with_claims(&claims)
    }

    /// Whether every feature in `needed` is one this package reads (the plain format needs none).
    #[must_use]
    pub fn covers_features(&self, needed: &[FeatureName]) -> bool {
        needed.iter().all(|one| self.reads_features.contains(one))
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
    /// By media type. Two ways, and no third:
    /// - a candidate that COUNTS ([`Finding::counting`]) names this type; or
    /// - a weaker candidate (the name, a claim) names this type AND a counting candidate names one of
    ///   [`FormatSpec::sub_class_of`] - the bytes prove only the general type (`text/plain`, `application/zip`), and
    ///   this format is a kind of it.
    ///
    /// A claim or a name that the bytes contradict opens nothing: a program that is called `invoice.pdf` is not
    /// answered by the PDF format, because PDF is no sub-class of a program.
    fn answers(&self, finding: &Finding) -> bool {
        if finding.counting().any(|c| c.media_type == self.media_type) {
            return true;
        }
        finding
            .candidates
            .iter()
            .any(|c| c.media_type == self.media_type)
            && finding
                .counting()
                .any(|c| self.sub_class_of.contains(&c.media_type))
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
