//! Why a names answer text was refused.
//!
//! Pattern: Value Object (a closed list of faults; nothing is guessed, a refused text is no answer).

/// A names answer text that is no answer of the grammar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NamesWireError {
    /// A line without `=`, or a key this grammar does not have.
    Line,
    /// `person=` missing, repeated or not a reference.
    Person,
    /// `name=` missing, repeated or blank.
    Name,
    /// `cursor=` repeated, empty, or not in a block of its own at the end.
    Cursor,
}

impl std::fmt::Display for NamesWireError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let what = match self {
            Self::Line => "a line that is no `key=value` of the grammar",
            Self::Person => "`person=` missing, repeated or not a reference",
            Self::Name => "`name=` missing, repeated or blank",
            Self::Cursor => "`cursor=` repeated, empty or not the last block",
        };
        write!(f, "names answer: {what}")
    }
}

impl std::error::Error for NamesWireError {}
