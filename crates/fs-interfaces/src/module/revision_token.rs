//! The revision of a record as the module wrote it: an opaque token the host carries and never reads.
//!
//! Pattern: Memento + Optimistic Lock token (the `ETag` of HTTP `If-Match`) - a read gives the token, the write sends it back as the
//! precondition. Deviation: the host never parses or compares it, the module alone does; so it is no number and no `fs_kernel_types::Revision`.

/// The revision text as the module served it ([`RecordView::revision`](super::RecordView::revision)) and as a caller sends it back
/// ([`Invocation::expected_revision`](super::Invocation::expected_revision)). Compared exactly, never interpreted.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RevisionToken(String);

impl RevisionToken {
    /// The ONE way in: the token of a wire text (a row's `revision`, an invocation's `expect`). Empty text is no token, so an empty
    /// token cannot exist (parse, don't validate); every reader and every writer of a token goes through here.
    #[must_use]
    pub fn from_wire_text(wire: &str) -> Option<Self> {
        (!wire.is_empty()).then(|| Self(wire.to_owned()))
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
        let token = RevisionToken::from_wire_text("7").expect("token");
        assert_eq!(token.wire(), "7");
        assert_eq!(Some(&token), RevisionToken::from_wire_text("7").as_ref());
        assert_ne!(Some(token), RevisionToken::from_wire_text("8"));
    }

    #[test]
    fn empty_wire_text_is_no_token() {
        assert_eq!(RevisionToken::from_wire_text(""), None);
        assert!(RevisionToken::from_wire_text("7").is_some());
    }

    #[test]
    fn a_token_never_serves_empty_text() {
        for text in ["0", " ", "a", "rev 1", "\u{0}"] {
            let token = RevisionToken::from_wire_text(text).expect("non-empty text is a token");
            assert_ne!(token.wire(), "");
            assert_eq!(token.wire(), text);
        }
    }
}
