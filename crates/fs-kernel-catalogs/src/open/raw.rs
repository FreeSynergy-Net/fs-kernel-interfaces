//! The raw view: a look at what nobody understands, never a reading.
//!
//! Pattern: Value Object with its one rule (`RawKind::of`).

/// How a raw view shows a thing. Closed: text or bytes, decided in ONE place ([`RawKind::of`]). A raw view is a look,
/// never a reading: the value carries no bytes, reaches no format and yields no command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RawKind {
    /// The head is valid text: shown as its source, nothing in it is interpreted.
    Text,
    /// Anything else: shown as hex with offsets.
    Bytes,
}

impl RawKind {
    /// Text when the head is valid UTF-8 without a NUL, or starts with a UTF-16 byte order mark; else bytes. A head cut
    /// in the middle of a UTF-8 character still counts as text (the cut is ours, not the file's).
    #[must_use]
    pub fn of(head: &[u8]) -> Self {
        if head.starts_with(&[0xFF, 0xFE]) || head.starts_with(&[0xFE, 0xFF]) {
            return Self::Text;
        }
        if head.contains(&0) {
            return Self::Bytes;
        }
        match std::str::from_utf8(head) {
            Ok(_) => Self::Text,
            // only a character cut off at the very end; a bad byte in the middle is not text
            Err(e) if e.error_len().is_none() => Self::Text,
            Err(_) => Self::Bytes,
        }
    }
}
