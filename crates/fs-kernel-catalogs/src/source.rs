//! Pattern: Value object – where a catalog gets descriptions from. Shape taken over from `fs-packages-core::source`
//! (which re-exports these after the move), so there is one `Source` for all kinds.

/// Id of a source.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceId(pub String);

/// One place descriptions come from (a Git repository, a peer, a server).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// Id.
    pub id: SourceId,
    /// Address.
    pub url: String,
    /// Whether entries from here are offered.
    pub enabled: bool,
    /// True for the built-in source of the kind; it can be disabled but never removed.
    pub reference: bool,
}
