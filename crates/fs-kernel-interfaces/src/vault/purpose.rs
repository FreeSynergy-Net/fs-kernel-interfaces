//! Why a lease is asked.
//!
//! Pattern: Value Object (parse, don't validate) - one to three dotted words, never a value. Moved here from the vault
//! service so the rule stands once (section 7a.8).

use std::fmt;

use fs_kernel_types::{CheckedName, TypeProblem};

/// The longest word of a purpose, in bytes.
const WORD_MAX: usize = 24;
/// The longest purpose, in bytes.
pub const PURPOSE_MAX: usize = 64;
/// A run of this many hex digits looks like a value and is refused.
const HEX_RUN: usize = 16;

/// Pattern: Value Object - why a lease is asked (`deploy.broadcast-start`): 1 to 3 words joined by dots, each `[a-z][a-z0-9-]*` of at
/// most 24 bytes, at most [`PURPOSE_MAX`] in all, and never a run of 16 or more hex digits. A naming contract for the caller,
/// not a proof: a caller never puts a value here.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Purpose(String);

fn word_formed(word: &str) -> bool {
    let mut bytes = word.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_lowercase())
        && word.len() <= WORD_MAX
        && word
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn has_hex_run(text: &str) -> bool {
    let mut run = 0;
    for b in text.bytes() {
        run = if b.is_ascii_digit() || (b'a'..=b'f').contains(&b) {
            run + 1
        } else {
            0
        };
        if run >= HEX_RUN {
            return true;
        }
    }
    false
}

impl CheckedName for Purpose {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if text.len() > PURPOSE_MAX {
            return Err(TypeProblem::TooLong);
        }
        let words: Vec<&str> = text.split('.').collect();
        if words.len() > 3 || !words.iter().all(|w| word_formed(w)) || has_hex_run(text) {
            return Err(TypeProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Purpose {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
