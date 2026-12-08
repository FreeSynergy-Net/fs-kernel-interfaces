//! The form the two names of this crate share.
//!
//! Pattern: Specification (one check, used by both names).

use fs_types::TypeProblem;

/// The longest [`NeedKey`](crate::NeedKey) or [`ReasonCode`](crate::ReasonCode), in bytes.
pub const DOTTED_NAME_MAX: usize = 64;

/// Whether `text` is a dotted lower-case word: parts joined by `.`, each a lower-case ASCII letter followed by
/// lower-case letters, digits or `-` (`no-rule`, `ballots.closed`).
pub(crate) fn dotted(text: &str) -> Result<(), TypeProblem> {
    if text.is_empty() {
        return Err(TypeProblem::Empty);
    }
    if text.len() > DOTTED_NAME_MAX {
        return Err(TypeProblem::TooLong);
    }
    let inside = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    let part = |p: &str| p.starts_with(|c: char| c.is_ascii_lowercase()) && p.bytes().all(inside);
    if !text.split('.').all(part) {
        return Err(TypeProblem::Character);
    }
    Ok(())
}
