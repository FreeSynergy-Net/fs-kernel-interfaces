//! A word of a rights vocabulary.
//!
//! Pattern: Value Object under a Layer Supertype (`CheckedName`) - checked once, then read as written.

use std::fmt;

use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;

/// The longest [`Term`], in bytes.
pub const TERM_MAX: usize = 64;

/// Pattern: Value Object - a word of the ODRL 2.2 common vocabulary (`odrl:distribute`, `odrl:attribute`) or of one of
/// our own (`fs:keep-private`): a lower-case prefix, a colon, and a local part of ASCII letters, digits and `-`.
///
/// What an action, a duty and a left operand IS, is data: a new one is a new word, never a new variant. The three names
/// [`Action`], [`DutyKind`] and [`Operand`] are the same kind of word with the role in the name (in ODRL a duty is
/// itself an action to do).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Term(String);

/// What someone may do, or must not do, or must do (`odrl:reproduce`, `odrl:distribute`, `odrl:derive` ...).
pub type Action = Term;
/// The kind of a duty: the action that has to be done (`odrl:attribute`, `odrl:shareAlike` ...).
pub type DutyKind = Term;
/// What a constraint looks at (`odrl:dateTime`, `odrl:purpose` ...).
pub type Operand = Term;

impl CheckedName for Term {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if text.len() > TERM_MAX {
            return Err(TypeProblem::TooLong);
        }
        let Some((prefix, local)) = text.split_once(':') else {
            return Err(TypeProblem::Character);
        };
        let prefix_ok = !prefix.is_empty() && prefix.bytes().all(|b| b.is_ascii_lowercase());
        let local_ok = local
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphabetic())
            && local
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if prefix_ok && local_ok {
            Ok(Self(text.to_owned()))
        } else {
            Err(TypeProblem::Character)
        }
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Term {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
