//! What a reference points to: the type and the record, as the two words every asker and owner of a name share.
//!
//! Pattern: Value Object - read once at the edge (type description, row, wire), afterwards no bare text.

/// Pattern: Value Object - the type a reference points to: `target` of the type field, the same word as `kinds[].object` of the
/// owner and the `type` of a form entry (the type of a source, `PageQuery::source_type`). Compared exactly (no case folding).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TargetType(String);

impl TargetType {
    /// The target as a type description says it; `None` for an empty one (such a field points anywhere and cannot be routed,
    /// a host says `ref-kind-unknown`).
    #[must_use]
    pub fn parse(target: &str) -> Option<Self> {
        (!target.is_empty()).then(|| Self(target.to_owned()))
    }

    /// The word, for the wire and for texts.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Pattern: Value Object - the identity of a record as the owner gave it (an AS2 id): opaque, never shown as a name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RecordId(String);

impl RecordId {
    /// The id as a row or a field value holds it; `None` for an empty value (nothing is referred to).
    #[must_use]
    pub fn parse(id: &str) -> Option<Self> {
        (!id.is_empty()).then(|| Self(id.to_owned()))
    }

    /// The id, for the wire and for the command that writes the reference.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
