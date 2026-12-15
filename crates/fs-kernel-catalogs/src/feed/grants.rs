//! Whether a kind of catalog grants something.
//!
//! Pattern: Value Object - a closed answer a kind gives about itself; the default is the fail-closed one.

/// What the objects of a kind can do to a right. Declared by the KIND ([`CatalogKind::grants`](crate::CatalogKind::grants)),
/// never guessed from the content of a file.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Grants {
    /// Its objects can name a right, a permit or a seat. The default: a kind must SAY that it grants nothing.
    Something,
    /// Its objects are only descriptions (a theme, a block, a form): nothing in them widens a right.
    Nothing,
}
