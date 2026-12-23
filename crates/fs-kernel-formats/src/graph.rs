//! The format graph: families of formats, the formats under them, and the questions asked of both.
//!
//! Pattern: Composite (a family has families above it; a format hangs under one or more families) plus pure Query functions, behind a
//! Facade (`FormatGraph`). The generic graph TYPE is `fs_kernel_registry::Graph`; this module owns the format side: its marker, its
//! wrapper and its only writer ([`Merge`]).
//!
//! Rules this module keeps (each is a test):
//! - A format attaches only under EXISTING families; it never creates one, and it cannot name anything that is not a family (an OS family
//!   or an object kind is not in this graph, so naming one is `NotAFamily`).
//! - `claims` are claims: the graph answers who CLAIMS a capability; the caller checks it at use.
//! - The ORDER among candidates comes from [`Order`] and [`Assignments`] (data of the directory or of the person), never from a
//!   declaration of a format. There is no rank field.
//! - Fails closed: two candidates and nobody said which one is [`Choice::Ambiguous`]; an unknown media type has no candidate.
//! - A format that claims more media types than the bound is refused, and a claim never takes over a type that is assigned to another format.
//!
//! Wrapper rule (rows of Advisor1/2): [`FormatGraph`] has no public constructor, no `Default`, no `Deref`/`DerefMut`, no writable
//! accessor, no `From<Graph>`, no `Deserialize`. The only way to get one is [`Merge::finish`].
//!
//! ```compile_fail
//! // Outside this crate nobody builds a FormatGraph by hand: its fields are private.
//! let _ = fs_kernel_formats::FormatGraph { };
//! ```
//!
//! ```compile_fail
//! // No Default: an empty graph out of thin air is a back door.
//! let _ = <fs_kernel_formats::FormatGraph as Default>::default();
//! ```
//!
//! ```compile_fail
//! // No conversion from the bare generic graph.
//! let g = fs_kernel_registry::Graph::<fs_kernel_formats::Formats>::default();
//! let _: fs_kernel_formats::FormatGraph = g.into();
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fs_kernel_registry::{Bounds, Graph, GraphRefused};

use fs_kernel_types::MediaType;

/// Marks the graph of formats. Public so that the owner's wrapper can name it in docs; a bare `Graph<Formats>` is never what a query takes.
#[derive(Debug)]
pub struct Formats;

fn checked(text: &str) -> bool {
    !text.is_empty()
        && text.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'.' | b'_')
        })
}

/// The key of a family of formats (`picture`, `package`, `text`): lower case, digits, `-`, `.`, `_`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FamilyKey(String);

impl FamilyKey {
    /// `None` when the text is empty or has a character outside the set.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        checked(text).then(|| Self(text.to_owned()))
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The key of one format (the package that handles it, `fs-format-docx`): same spelling as [`FamilyKey`].
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeKey(String);

impl NodeKey {
    /// `None` when the text is empty or has a character outside the set.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        checked(text).then(|| Self(text.to_owned()))
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// What a format claims to do. A CLAIM: checked at use, never trusted for a decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Capability {
    /// Reads the format into our model.
    Read,
    /// Writes our model in the format.
    Write,
    /// Says from bytes or a name whether a thing is this format.
    Detect,
    /// Is a step of a conversion (a capability only: nobody converts format to format by an edge).
    Convert,
}

/// One format as it asks to be attached.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct FormatNode {
    /// The format's key.
    pub key: NodeKey,
    /// The families it asks to hang under (at least one, all existing).
    pub families: Vec<FamilyKey>,
    /// The media types it claims.
    pub media_types: Vec<MediaType>,
    /// What it claims to do.
    pub claims: BTreeSet<Capability>,
}

impl FormatNode {
    /// A node that claims nothing yet.
    #[must_use]
    pub fn new(key: NodeKey, families: Vec<FamilyKey>) -> Self {
        Self {
            key,
            families,
            media_types: Vec::new(),
            claims: BTreeSet::new(),
        }
    }

    /// With these media types.
    #[must_use]
    pub fn with_media_types(mut self, media_types: Vec<MediaType>) -> Self {
        self.media_types = media_types;
        self
    }

    /// With these claims.
    #[must_use]
    pub fn with_claims(mut self, claims: &[Capability]) -> Self {
        self.claims = claims.iter().copied().collect();
        self
    }
}

/// Why a format was not attached (or a family not added). Nothing changed.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AttachRefused {
    /// The graph refused (taken key, bound, cycle ...).
    Graph(GraphRefused),
    /// The format names no family.
    NoFamily(String),
    /// A named parent is not a family of this graph (unknown, or another source's key such as an OS family or an object kind).
    NotAFamily(String),
    /// More media types than the bound of this graph: a format that claims everything.
    TooManyMediaTypes(String),
    /// The proof of the directory is for another purpose than the one the caller expects (a proof for a package is no proof for a
    /// catalog).
    WrongProof {
        /// What the caller expects.
        expected: String,
        /// What the proof was made for.
        found: String,
    },
}

impl AttachRefused {
    /// The code for stderr and messages.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Graph(g) => g.code(),
            Self::NoFamily(_) => "format-no-family",
            Self::NotAFamily(_) => "format-not-a-family",
            Self::TooManyMediaTypes(_) => "format-too-many-media-types",
            Self::WrongProof { .. } => "format-wrong-proof",
        }
    }
}

impl fmt::Display for AttachRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Graph(g) => g.fmt(f),
            Self::NoFamily(k) | Self::NotAFamily(k) | Self::TooManyMediaTypes(k) => {
                write!(f, "{}: {k}", self.code())
            }
            Self::WrongProof { expected, found } => {
                write!(f, "{}: expected {expected}, found {found}", self.code())
            }
        }
    }
}

impl std::error::Error for AttachRefused {}

impl From<GraphRefused> for AttachRefused {
    fn from(g: GraphRefused) -> Self {
        Self::Graph(g)
    }
}

/// The limits of one format graph, as DATA.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The bounds of the generic graph.
    pub graph: Bounds,
    /// How many media types one format may claim.
    pub max_media_types: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            graph: Bounds::default(),
            max_media_types: 16,
        }
    }
}

/// The graph of formats. Built only by [`Merge::finish`]; read by the queries below.
#[derive(Debug)]
pub struct FormatGraph {
    graph: Graph<Formats>,
    families: BTreeSet<String>,
    nodes: BTreeMap<String, FormatNode>,
}

/// What [`FormatGraph::choose`] found.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Choice<'a> {
    /// Nobody claims it.
    None,
    /// This one (assigned, or the only candidate, or the first by the order).
    One(&'a FormatNode),
    /// More than one candidate and nobody said which: the caller asks.
    Ambiguous(Vec<&'a FormatNode>),
}

/// The order among candidates: keys, first wins. Data of the directory or of the person's setting.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Order(Vec<NodeKey>);

impl Order {
    /// An order from these keys, first = preferred.
    #[must_use]
    pub fn new(keys: Vec<NodeKey>) -> Self {
        Self(keys)
    }

    fn rank(&self, key: &NodeKey) -> Option<usize> {
        self.0.iter().position(|k| k == key)
    }
}

/// Which format is SET for a media type. The person's assignments come from the settings module, the directory's with its signature;
/// never from a declaration of a format.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Assignments(BTreeMap<String, NodeKey>);

impl Assignments {
    /// Set `node` for `media_type`; a later call for the same type replaces it.
    pub fn set(&mut self, media_type: &MediaType, node: NodeKey) {
        self.0.insert(media_type.as_str().to_owned(), node);
    }

    fn get(&self, media_type: &MediaType) -> Option<&NodeKey> {
        self.0.get(media_type.as_str())
    }
}

impl FormatGraph {
    /// The formats that hang under `family` (at any depth) and CLAIM `capability`, in key order. An unknown family: none.
    #[must_use]
    pub fn under(&self, family: &FamilyKey, capability: Capability) -> Vec<&FormatNode> {
        self.nodes
            .values()
            .filter(|n| {
                n.claims.contains(&capability)
                    && self.graph.is_under(n.key.as_str(), family.as_str())
            })
            .collect()
    }

    /// The formats that claim this media type and `capability`, in key order.
    #[must_use]
    pub fn for_media_type(
        &self,
        media_type: &MediaType,
        capability: Capability,
    ) -> Vec<&FormatNode> {
        self.nodes
            .values()
            .filter(|n| n.claims.contains(&capability) && n.media_types.contains(media_type))
            .collect()
    }

    /// The families above `family`, nearest first.
    #[must_use]
    pub fn ancestors_of_family(&self, family: &FamilyKey) -> Vec<String> {
        if self.families.contains(family.as_str()) {
            self.graph.ancestors(family.as_str())
        } else {
            Vec::new()
        }
    }

    /// Pick the format for a media type and a capability. The assignment wins (if the assigned format claims the capability); else the
    /// only candidate; else the first candidate by `order`; else [`Choice::Ambiguous`].
    #[must_use]
    pub fn choose<'a>(
        &'a self,
        media_type: &MediaType,
        capability: Capability,
        order: &Order,
        assigned: &Assignments,
    ) -> Choice<'a> {
        let candidates = self.for_media_type(media_type, capability);
        if let Some(set) = assigned.get(media_type) {
            return match candidates.iter().find(|n| &n.key == set) {
                Some(n) => Choice::One(n),
                // The assigned format does not claim it (any more): never fall through to a stranger.
                None => Choice::None,
            };
        }
        match candidates.len() {
            0 => Choice::None,
            1 => Choice::One(candidates[0]),
            _ => {
                let best = candidates
                    .iter()
                    .filter_map(|n| order.rank(&n.key).map(|r| (r, *n)))
                    .min_by_key(|(r, _)| *r);
                best.map_or(Choice::Ambiguous(candidates), |(_, n)| Choice::One(n))
            }
        }
    }
}

/// The only writer of a [`FormatGraph`]: families first (from the directory), then formats that attach under them.
#[derive(Debug)]
pub struct Merge {
    graph: Graph<Formats>,
    families: BTreeSet<String>,
    nodes: BTreeMap<String, FormatNode>,
    limits: Limits,
}

impl Merge {
    /// Start with these limits and no family. Test-only (feature `fake`, never in a release tree): a graph of a release is built by
    /// [`Merge::from_directory`], from a directory that was checked.
    #[cfg(any(test, feature = "fake"))]
    #[must_use]
    pub fn start(limits: Limits) -> Self {
        Self::begin(limits)
    }

    pub(crate) fn begin(limits: Limits) -> Self {
        Self {
            graph: Graph::new(limits.graph),
            families: BTreeSet::new(),
            nodes: BTreeMap::new(),
            limits,
        }
    }

    /// Add a family under existing families (the directory's act: a format never calls this).
    ///
    /// # Errors
    /// [`AttachRefused::Graph`]: taken key, unknown parent, a bound.
    pub fn family(
        &mut self,
        key: &FamilyKey,
        above: &[FamilyKey],
    ) -> Result<&mut Self, AttachRefused> {
        let parents: Vec<&str> = above.iter().map(FamilyKey::as_str).collect();
        if let Some(bad) = parents.iter().find(|p| !self.families.contains(**p)) {
            return Err(AttachRefused::NotAFamily((*bad).to_owned()));
        }
        self.graph.add(key.as_str(), &parents)?;
        self.families.insert(key.as_str().to_owned());
        Ok(self)
    }

    /// Attach a format under existing families.
    ///
    /// # Errors
    /// [`AttachRefused`]: no family named, a parent that is not a family, too many media types, or a refusal of the graph. Nothing changed.
    pub fn attach(&mut self, node: FormatNode) -> Result<&mut Self, AttachRefused> {
        if node.families.is_empty() {
            return Err(AttachRefused::NoFamily(node.key.as_str().to_owned()));
        }
        if let Some(bad) = node
            .families
            .iter()
            .find(|f| !self.families.contains(f.as_str()))
        {
            return Err(AttachRefused::NotAFamily(bad.as_str().to_owned()));
        }
        if node.media_types.len() > self.limits.max_media_types {
            return Err(AttachRefused::TooManyMediaTypes(
                node.key.as_str().to_owned(),
            ));
        }
        let parents: Vec<&str> = node.families.iter().map(FamilyKey::as_str).collect();
        self.graph.add(node.key.as_str(), &parents)?;
        self.nodes.insert(node.key.as_str().to_owned(), node);
        Ok(self)
    }

    /// The finished graph.
    #[must_use]
    pub fn finish(self) -> FormatGraph {
        FormatGraph {
            graph: self.graph,
            families: self.families,
            nodes: self.nodes,
        }
    }
}

#[cfg(test)]
mod tests;
