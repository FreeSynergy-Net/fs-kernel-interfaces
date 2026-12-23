//! Whether a command wants the revision the caller saw (`"expect"` in `commands.json`).
//!
//! Pattern: Value Object (+ Tolerant Reader) - the closed words of the file plus one open case, so a new word never breaks an old
//! reader (same shape as [`Access`](crate::Access)). Deviation: the open case is NOT harmless; the host reads it as `Required`
//! (fail closed), because a skipped compare-and-set loses a write.

/// What a command says about the revision: it wants none, or the caller must send the one it saw (`Invocation.expect`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Expect {
    /// No revision is checked (a word that is not declared is this).
    #[default]
    None,
    /// The caller must send the revision it saw; without it the host refuses before sending.
    Required,
    /// Any other word; kept as written, never refused, and read as [`Expect::Required`].
    Other(String),
}

impl Expect {
    /// Reads the word of `"expect"`; an unknown word becomes [`Expect::Other`].
    #[must_use]
    pub fn from_word(word: &str) -> Self {
        match word {
            "none" => Self::None,
            "required" => Self::Required,
            other => Self::Other(other.to_owned()),
        }
    }

    /// Must the caller send a revision? `true` for `Required` and for any word an old reader does not know (fail closed).
    #[must_use]
    pub fn is_required(&self) -> bool {
        !matches!(self, Self::None)
    }
}

#[cfg(test)]
mod tests {
    use super::Expect;

    #[test]
    fn words_are_read_and_an_unknown_one_is_kept_and_required() {
        assert_eq!(Expect::from_word("none"), Expect::None);
        assert_eq!(Expect::from_word("required"), Expect::Required);
        assert_eq!(
            Expect::from_word("optional"),
            Expect::Other("optional".into())
        );
        assert!(!Expect::None.is_required());
        assert!(Expect::Required.is_required());
        assert!(Expect::from_word("optional").is_required());
        assert_eq!(Expect::default(), Expect::None);
    }
}
