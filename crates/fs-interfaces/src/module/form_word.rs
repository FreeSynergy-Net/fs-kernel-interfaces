//! The words of a form entry: [`FormWord`] (a name) and [`FieldBasic`] (the basic type of a field).
//!
//! Pattern: Value Object (parse once at the edge) - split from `form_entry.rs`; the entry that uses them stays there.

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;

/// The longest word of a form, a field or a channel, in bytes.
pub const FORM_WORD_MAX: usize = 64;

/// Pattern: Value Object - a name in a `forms.json` entry (form `rows`, field `percentComplete`, channel value `publisher-key`):
/// a letter, then letters, digits and `-`, at most [`FORM_WORD_MAX`] bytes. Compared exactly.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FormWord(String);

impl CheckedName for FormWord {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(TypeProblem::Empty);
        };
        if text.len() > FORM_WORD_MAX {
            return Err(TypeProblem::TooLong);
        }
        let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'-';
        if !first.is_ascii_alphabetic() || !text.bytes().all(plain) {
            return Err(TypeProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for FormWord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Value Object - the basic type of a field as `forms.json` says it (`fields`: `text`, `number`, `date-time` ...), the same words as
/// the basic types of the form binding. An unknown word is refused, never kept as "unknown".
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum FieldBasic {
    /// `text`.
    Text,
    /// `email`.
    Email,
    /// `phone`.
    Phone,
    /// `number`.
    Number,
    /// `bool`.
    Bool,
    /// `date`.
    Date,
    /// `date-time`.
    DateTime,
    /// `choice`.
    Choice,
    /// `reference`.
    Reference,
    /// `keywords`.
    Keywords,
    /// `link`.
    Link,
    /// `image`.
    Image,
}

impl FieldBasic {
    const ALL: [Self; 12] = [
        Self::Text,
        Self::Email,
        Self::Phone,
        Self::Number,
        Self::Bool,
        Self::Date,
        Self::DateTime,
        Self::Choice,
        Self::Reference,
        Self::Keywords,
        Self::Link,
        Self::Image,
    ];

    /// The word of `forms.json`.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Email => "email",
            Self::Phone => "phone",
            Self::Number => "number",
            Self::Bool => "bool",
            Self::Date => "date",
            Self::DateTime => "date-time",
            Self::Choice => "choice",
            Self::Reference => "reference",
            Self::Keywords => "keywords",
            Self::Link => "link",
            Self::Image => "image",
        }
    }

    /// The basic type of a word; `None` for every other word (`unknown` too).
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|b| b.word() == word)
    }
}
