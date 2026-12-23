//! ONE generic kind graph: nodes with several parents, no cycles, bounds as data, pure queries.
//!
//! Pattern: Composite (a node and its parents; the graph is a DAG) with pure Query functions. Deviation: none. This leaf holds the TYPE
//! only. It reads no file and no network, and it names no domain: each owner (formats, OS families, object kinds) wraps `Graph<S>` in
//! its own type whose ONLY constructor is the owner's writer, and defines its own marker `S` next to that wrapper. A bare
//! `Graph<S>` is therefore never what a query API takes.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::marker::PhantomData;

/// The bounds of one graph, as DATA the owner hands in (no constant of ours decides how big a graph may be).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    /// How many nodes at most.
    pub max_nodes: usize,
    /// How many parents one node may have.
    pub max_parents: usize,
    /// How long the longest chain from a node up to a root may be (a root has depth 1).
    pub max_depth: usize,
}

impl Default for Bounds {
    /// Small on purpose: an owner that needs more says so with its own data.
    fn default() -> Self {
        Self {
            max_nodes: 256,
            max_parents: 4,
            max_depth: 8,
        }
    }
}

/// Why a node was not added or attached. Nothing changed in the graph.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GraphRefused {
    /// The key is empty.
    EmptyKey,
    /// The key is taken: never replaced.
    Taken(String),
    /// A parent is not in the graph (parents come first, so no loop can be written by `add`).
    UnknownParent(String),
    /// The node names itself or the same parent twice.
    BadParents(String),
    /// More parents than [`Bounds::max_parents`].
    TooManyParents(String),
    /// A chain longer than [`Bounds::max_depth`] would arise.
    TooDeep(String),
    /// More nodes than [`Bounds::max_nodes`].
    TooManyNodes,
    /// The attach would make the node its own ancestor.
    Cycle(String),
}

impl GraphRefused {
    /// The code for stderr and messages.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::EmptyKey => "graph-key-empty",
            Self::Taken(_) => "graph-key-taken",
            Self::UnknownParent(_) => "graph-parent-unknown",
            Self::BadParents(_) => "graph-parents-bad",
            Self::TooManyParents(_) => "graph-too-many-parents",
            Self::TooDeep(_) => "graph-too-deep",
            Self::TooManyNodes => "graph-too-many-nodes",
            Self::Cycle(_) => "graph-cycle",
        }
    }
}

impl fmt::Display for GraphRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyKey | Self::TooManyNodes => f.write_str(self.code()),
            Self::Taken(k)
            | Self::UnknownParent(k)
            | Self::BadParents(k)
            | Self::TooManyParents(k)
            | Self::TooDeep(k)
            | Self::Cycle(k) => write!(f, "{}: {k}", self.code()),
        }
    }
}

impl std::error::Error for GraphRefused {}

/// A directed acyclic graph of keys. `S` marks whose graph it is and never holds data.
pub struct Graph<S> {
    parents: BTreeMap<String, Vec<String>>,
    bounds: Bounds,
    source: PhantomData<fn() -> S>,
}

impl<S> Graph<S> {
    /// An empty graph with these bounds.
    #[must_use]
    pub fn new(bounds: Bounds) -> Self {
        Self {
            parents: BTreeMap::new(),
            bounds,
            source: PhantomData,
        }
    }

    /// Add a node whose parents are all in the graph already.
    ///
    /// # Errors
    /// [`GraphRefused`]: empty or taken key, unknown or repeated parent, a bound passed; nothing changed.
    pub fn add(&mut self, key: &str, parents: &[&str]) -> Result<(), GraphRefused> {
        if key.is_empty() {
            return Err(GraphRefused::EmptyKey);
        }
        if self.parents.contains_key(key) {
            return Err(GraphRefused::Taken(key.to_owned()));
        }
        if self.parents.len() >= self.bounds.max_nodes {
            return Err(GraphRefused::TooManyNodes);
        }
        if parents.len() > self.bounds.max_parents {
            return Err(GraphRefused::TooManyParents(key.to_owned()));
        }
        let distinct: BTreeSet<&str> = parents.iter().copied().collect();
        if distinct.len() != parents.len() || distinct.contains(key) {
            return Err(GraphRefused::BadParents(key.to_owned()));
        }
        if let Some(missing) = parents.iter().find(|p| !self.parents.contains_key(**p)) {
            return Err(GraphRefused::UnknownParent((*missing).to_owned()));
        }
        let depth = 1 + parents.iter().map(|p| self.depth_of(p)).max().unwrap_or(0);
        if depth > self.bounds.max_depth {
            return Err(GraphRefused::TooDeep(key.to_owned()));
        }
        self.parents.insert(
            key.to_owned(),
            parents.iter().map(|p| (*p).to_owned()).collect(),
        );
        Ok(())
    }

    /// Add one more parent to a node that is in the graph.
    ///
    /// # Errors
    /// [`GraphRefused`]: unknown node or parent, a repeat, a bound passed, or a cycle; nothing changed.
    pub fn attach(&mut self, key: &str, parent: &str) -> Result<(), GraphRefused> {
        let Some(own) = self.parents.get(key) else {
            return Err(GraphRefused::UnknownParent(key.to_owned()));
        };
        if !self.parents.contains_key(parent) {
            return Err(GraphRefused::UnknownParent(parent.to_owned()));
        }
        if parent == key || own.iter().any(|p| p == parent) {
            return Err(GraphRefused::BadParents(key.to_owned()));
        }
        if own.len() + 1 > self.bounds.max_parents {
            return Err(GraphRefused::TooManyParents(key.to_owned()));
        }
        if self.is_under(parent, key) {
            return Err(GraphRefused::Cycle(key.to_owned()));
        }
        // The longest chain below `key` plus the new chain above `parent`.
        let below = self.height_of(key);
        if self.depth_of(parent) + 1 + below > self.bounds.max_depth {
            return Err(GraphRefused::TooDeep(key.to_owned()));
        }
        if let Some(list) = self.parents.get_mut(key) {
            list.push(parent.to_owned());
        }
        Ok(())
    }

    /// Whether the graph holds this key.
    #[must_use]
    pub fn contains(&self, key: &str) -> bool {
        self.parents.contains_key(key)
    }

    /// How many nodes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.parents.len()
    }

    /// Whether there is none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.parents.is_empty()
    }

    /// The direct parents, in the order they were given. Unknown key: none.
    #[must_use]
    pub fn parents(&self, key: &str) -> &[String] {
        self.parents.get(key).map_or(&[], Vec::as_slice)
    }

    /// Every ancestor of `key` (not `key` itself), breadth first, each once. Unknown key: none.
    #[must_use]
    pub fn ancestors(&self, key: &str) -> Vec<String> {
        let mut seen = BTreeSet::new();
        let mut out = Vec::new();
        let mut queue: VecDeque<&str> = self.parents(key).iter().map(String::as_str).collect();
        while let Some(next) = queue.pop_front() {
            if seen.insert(next) {
                out.push(next.to_owned());
                queue.extend(self.parents(next).iter().map(String::as_str));
            }
        }
        out
    }

    /// Every descendant of `key` (not `key` itself), in key order, each once. Unknown key: none.
    #[must_use]
    pub fn descendants(&self, key: &str) -> Vec<String> {
        if !self.contains(key) {
            return Vec::new();
        }
        self.parents
            .keys()
            .filter(|k| k.as_str() != key && self.is_under(k, key))
            .cloned()
            .collect()
    }

    /// Whether `key` is `ancestor` or has it among its ancestors. An unknown key on either side: false.
    #[must_use]
    pub fn is_under(&self, key: &str, ancestor: &str) -> bool {
        if !self.contains(key) || !self.contains(ancestor) {
            return false;
        }
        key == ancestor || self.ancestors(key).iter().any(|a| a == ancestor)
    }

    /// Chain length from `key` up to its furthest root (a root has 1).
    fn depth_of(&self, key: &str) -> usize {
        1 + self
            .parents(key)
            .iter()
            .map(|p| self.depth_of(p))
            .max()
            .unwrap_or(0)
    }

    /// Chain length from `key` down to its furthest descendant, `key` itself not counted.
    fn height_of(&self, key: &str) -> usize {
        self.parents
            .iter()
            .filter(|(_, ps)| ps.iter().any(|p| p == key))
            .map(|(k, _)| 1 + self.height_of(k))
            .max()
            .unwrap_or(0)
    }
}

impl<S> Default for Graph<S> {
    fn default() -> Self {
        Self::new(Bounds::default())
    }
}

impl<S> fmt::Debug for Graph<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.parents.iter()).finish()
    }
}

#[cfg(test)]
mod tests;
