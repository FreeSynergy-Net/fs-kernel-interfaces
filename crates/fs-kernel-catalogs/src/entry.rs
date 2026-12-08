//! Pattern: Value object + Template – what every description has in common, whatever the kind of catalog.

use std::any::Any;

/// Id of an entry inside its catalog (software: the `AppStream` component id).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntryId(pub String);

/// Pattern: Value Object (behind a trait) - One description in a catalog. The generic functions (list, search, compare, a list on screen) need only this;
/// a kind hands out its own type behind it (software: [`crate::software::Offer`]) and a caller that knows the kind
/// gets it back through [`Entry::as_any`].
///
/// When the data-model session lands the parent trait, `Entry` extends it (identity, kind, `toTree`).
pub trait Entry: Send + Sync {
    /// The id.
    fn id(&self) -> EntryId;
    /// The name to show.
    fn title(&self) -> String;
    /// One line.
    fn summary(&self) -> String;
    /// A value that changes whenever the description changes (software: version plus the hashes of its artifacts).
    /// [`Catalog::compare`](crate::Catalog::compare) calls two entries with the same id and another revision "changed".
    fn revision(&self) -> String;
    /// A named fact of the kind's standard, as text (`homepage`, `license` ...); `None` when the entry has none.
    fn property(&self, key: &str) -> Option<String>;
    /// Whether the fact `key` has the value `value`. The default asks [`Entry::property`]; a kind overrides it for
    /// facts that have SEVERAL values (software: every media type an offer reads). A catalog answers
    /// [`Query::facts`](crate::Query) with this question, never by comparing `property` itself.
    fn holds(&self, key: &str, value: &str) -> bool {
        self.property(key).as_deref() == Some(value)
    }
    /// The kind's own type.
    fn as_any(&self) -> &dyn Any;
}
