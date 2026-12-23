//! The graph of kinds, to draw.
//!
//! Pattern: Data Transfer Object - nodes and edges, nothing else.

use crate::ActorKindKey;

/// Pattern: Value Object - one edge: `child` is a kind of `parent`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Extends {
    /// The kind that extends.
    pub child: ActorKindKey,
    /// The kind it extends.
    pub parent: ActorKindKey,
}

/// Pattern: Data Transfer Object - all kinds and who extends whom.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KindGraph {
    /// Every kind.
    pub nodes: Vec<ActorKindKey>,
    /// Every edge.
    pub edges: Vec<Extends>,
}
