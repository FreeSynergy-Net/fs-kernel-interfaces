//! The form the two names of this crate share.
//!
//! Pattern: Specification (one check, used by both names).

use fs_kernel_types::TypeProblem;

/// The longest [`NeedKey`](crate::NeedKey) or [`ReasonCode`](crate::ReasonCode), in bytes.
pub const DOTTED_NAME_MAX: usize = 64;

/// Whether `text` is a dotted lower-case word: parts joined by `.`, each a lower-case ASCII letter followed by
/// lower-case letters, digits or single `-`, never ending in `-` (`no-rule`, `ballots.closed`). `const`, so a bad
/// constant does not compile.
pub(crate) const fn dotted(text: &str) -> Result<(), TypeProblem> {
    let bytes = text.as_bytes();
    if bytes.is_empty() {
        return Err(TypeProblem::Empty);
    }
    if bytes.len() > DOTTED_NAME_MAX {
        return Err(TypeProblem::TooLong);
    }
    let mut at = 0;
    let (mut part_starts, mut after_hyphen) = (true, false);
    while at < bytes.len() {
        match bytes[at] {
            b'a'..=b'z' => (part_starts, after_hyphen) = (false, false),
            b'0'..=b'9' if !part_starts => after_hyphen = false,
            b'-' if !part_starts && !after_hyphen => after_hyphen = true,
            b'.' if !part_starts && !after_hyphen => part_starts = true,
            _ => return Err(TypeProblem::Character),
        }
        at += 1;
    }
    if part_starts || after_hyphen {
        return Err(TypeProblem::Character);
    }
    Ok(())
}
