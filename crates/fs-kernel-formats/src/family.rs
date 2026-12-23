//! The small words of the format graph that a DECLARATION names: a family, a format's key, what a format claims, and the format as a node.
//!
//! Pattern: Value Object (checked names, a claim set). They stay in this leaf because `FormatSpec` names them (`families`, `to_node`) and the
//! software offer of the catalogs embeds `FormatSpec`; the graph that holds them (`FormatGraph`, the writer `Merge`, the directory) lives in
//! `fs-lib-formats`, which depends on this crate, never the other way round.

use std::collections::BTreeSet;

use fs_kernel_types::MediaType;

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
