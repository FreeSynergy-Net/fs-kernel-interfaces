//! The words of a form entry: [`FormWord`] (a name) and [`FieldBasic`] (the basic type of a field).
//!
//! Pattern: Value Object (parse once at the edge) - split from `form_entry.rs`; the entry that uses them stays there.

use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{BasicType, TypeProblem};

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

/// Pattern: Value Object - the basic type of a field as `forms.json` says it (`fields`: `text`, `number`, `date-time`, `measure` ...), the
/// forms-side view of [`BasicType`] of fs-kernel-types: ONE table ([`FieldBasic::TABLE`]) holds word and basic type, nothing else lists them.
/// An unknown word is refused, never kept as "unknown".
///
/// Left out of forms (a `BasicType` with no word here, a field of it is shown by the sheet-to-forms mapping of the host, not by a word of
/// `forms.json`): `Name`, `Address`, `Place`, `Language`, `Key`, `Time`, `Color`, `TimeZone`, `LocalDateTime`, `ObjectId`, `InlineText`,
/// `MediaType`, `Gtin`, `Secret`, `Line`, `Prose` and `Unknown`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum FieldBasic {
    /// `text`.
    Text,
    /// `email`.
    Email,
    /// `phone`.
    Phone,
    /// `number` (a whole number of the sheet, `Integer`).
    Number,
    /// `bool` (`Flag`).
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
    /// `multilineText`.
    MultilineText,
    /// `whole` (a whole number from 0 up).
    Whole,
    /// `duration` (a span of time).
    Duration,
    /// `measure` (a number with a unit; may declare its dimension).
    Measure,
}

impl FieldBasic {
    /// The one table: this basic, its word of `forms.json`, its `BasicType`. Every basic is listed once, in order.
    pub const TABLE: [(Self, &'static str, BasicType); 16] = [
        (Self::Text, "text", BasicType::Text),
        (Self::Email, "email", BasicType::Email),
        (Self::Phone, "phone", BasicType::Phone),
        (Self::Number, "number", BasicType::Integer),
        (Self::Bool, "bool", BasicType::Flag),
        (Self::Date, "date", BasicType::Date),
        (Self::DateTime, "date-time", BasicType::DateTime),
        (Self::Choice, "choice", BasicType::Choice),
        (Self::Reference, "reference", BasicType::Reference),
        (Self::Keywords, "keywords", BasicType::Keywords),
        (Self::Link, "link", BasicType::Link),
        (Self::Image, "image", BasicType::Image),
        (
            Self::MultilineText,
            "multilineText",
            BasicType::MultilineText,
        ),
        (Self::Whole, "whole", BasicType::Whole),
        (Self::Duration, "duration", BasicType::Duration),
        (Self::Measure, "measure", BasicType::Measure),
    ];

    fn row(self) -> &'static (Self, &'static str, BasicType) {
        Self::TABLE
            .iter()
            .find(|(basic, _, _)| *basic == self)
            .expect("every FieldBasic is in the table (a test checks it)")
    }

    /// The word of `forms.json`.
    #[must_use]
    pub fn word(self) -> &'static str {
        self.row().1
    }

    /// The `BasicType` of fs-kernel-types this basic stands for.
    #[must_use]
    pub fn basic_type(self) -> BasicType {
        self.row().2
    }

    /// The basic type of a word; `None` for every other word (`unknown` too).
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        Self::TABLE
            .iter()
            .find(|(_, w, _)| *w == word)
            .map(|(basic, _, _)| *basic)
    }

    /// The basic of a `BasicType`; `None` for one that forms leave out (see the type doc).
    #[must_use]
    pub fn from_basic_type(basic: BasicType) -> Option<Self> {
        Self::TABLE
            .iter()
            .find(|(_, _, t)| *t == basic)
            .map(|(b, _, _)| *b)
    }
}
