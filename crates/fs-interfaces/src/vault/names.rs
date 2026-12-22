//! The names a vault call is about.
//!
//! Pattern: Value Object under a Layer Supertype (`CheckedName`) - parse, don't validate: text becomes one of these once, at the edge.

use std::fmt;

use fs_kernel_types::{CheckedName, TypeProblem};

fn lower_word(text: &str, max: usize, inside: &[u8]) -> Result<(), TypeProblem> {
    let Some(first) = text.bytes().next() else {
        return Err(TypeProblem::Empty);
    };
    if text.len() > max {
        return Err(TypeProblem::TooLong);
    }
    let ok = first.is_ascii_lowercase()
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || inside.contains(&b));
    if ok {
        Ok(())
    } else {
        Err(TypeProblem::Character)
    }
}

macro_rules! checked {
    ($(#[$doc:meta])* $name:ident, $max:expr, $inside:expr) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl CheckedName for $name {
            fn parse(text: &str) -> Result<Self, TypeProblem> {
                lower_word(text, $max, $inside)?;
                Ok(Self(text.to_owned()))
            }

            fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

checked!(
    /// Pattern: Value Object - the name of a form field that holds a secret (`stream-key`): `[a-z][a-z0-9_-]*`, at most 64 bytes.
    FieldName,
    64,
    b"-_"
);
checked!(
    /// Pattern: Value Object - the kind of a vault entry (`password`, `stream-key`, `api-key`): `[a-z][a-z0-9-]*`, at most 48 bytes.
    EntryKind,
    48,
    b"-"
);

/// The longest label, in bytes.
pub const LABEL_MAX: usize = 128;

/// Pattern: Value Object - what the person calls an entry: 1 to [`LABEL_MAX`] bytes, no control character. A label is data of the
/// person's own surface; it never goes to a door that asks (review D5b).
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryLabel(String);

impl CheckedName for EntryLabel {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.trim().is_empty() {
            return Err(TypeProblem::Empty);
        }
        if text.len() > LABEL_MAX {
            return Err(TypeProblem::TooLong);
        }
        if text.chars().any(char::is_control) {
            return Err(TypeProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

/// Labels like "bank PIN" are data too: `Debug` hides the text.
impl fmt::Debug for EntryLabel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EntryLabel(<hidden>)")
    }
}

impl fmt::Display for EntryLabel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
