//! The revision of a record as the module wrote it: an opaque token the host carries and never reads.
//!
//! Pattern: Memento + Optimistic Lock token (the `ETag` of HTTP `If-Match`) - a read gives the token, the write sends it back as the
//! precondition. Deviation: the host never parses or compares it, the module alone does; so it is no number and no `fs_types::Revision`.

/// The revision text as the module served it ([`RecordView::revision`](super::RecordView::revision)) and as a caller sends it back
/// ([`Invocation::expected_revision`](super::Invocation::expected_revision)). Compared exactly, never interpreted.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RevisionToken(String);

impl RevisionToken {
    /// The token as it stands on the wire (a row's `revision`, an invocation's `expect`).
    #[must_use]
    pub fn from_wire(wire: String) -> Self {
        Self(wire)
    }

    /// The text, for the wire (`RecordView.revision`, `Invocation.expect`) and nothing else.
    #[must_use]
    pub fn wire(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::RevisionToken;

    #[test]
    fn the_wire_text_comes_back_unchanged() {
        let token = RevisionToken::from_wire("7".to_owned());
        assert_eq!(token.wire(), "7");
        assert_eq!(token, RevisionToken::from_wire("7".to_owned()));
        assert_ne!(token, RevisionToken::from_wire("8".to_owned()));
    }
}
