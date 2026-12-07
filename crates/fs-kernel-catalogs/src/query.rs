//! Pattern: Value object – what a caller asks a catalog and what comes back, one page at a time.

use crate::Entry;

/// One page of a long list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// `None` for the first page, else [`Listing::next`] of the page before.
    pub cursor: Option<String>,
    /// At most this many entries.
    pub limit: usize,
}

/// A search: free text and exact facts, both optional. An empty query is the whole list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    /// Words looked for in title and summary (and whatever else the kind indexes).
    pub text: String,
    /// Exact facts `(key, value)`, each asked with [`Entry::holds`] (a fact may have several values); all must hold.
    pub facts: Vec<(String, String)>,
    /// Which page.
    pub page: Page,
}

/// One page of entries.
pub struct Listing {
    /// The entries, in the catalog's order.
    pub entries: Vec<Box<dyn Entry>>,
    /// The cursor of the next page; `None` after the last.
    pub next: Option<String>,
}
