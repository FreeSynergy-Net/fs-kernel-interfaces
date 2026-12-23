//! The value of the channel `mark` (`rows@1.1.0`, `single-record@1.3.0`): which kind of actor a record is, shown as a mark.
//!
//! Pattern: Value Object under a Layer Supertype (`fs_kernel_types::contract_name::CheckedName`) - checked once, an object from there on.
//! The form of the key is that of an actor-kind key (`<package>.<name>`), so the contract of actor kinds fills the same channel with
//! its keys and nothing here changes.

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;

/// The longest key of a mark, in bytes.
pub const MARK_KEY_MAX: usize = 128;

/// The name of the channel in the forms that carry a mark.
pub const MARK_CHANNEL: &str = "mark";

/// Pattern: Value Object - the key of the kind of actor a record is marked as (`core.ai`): `<package>.<name>`, each part a lower-case
/// letter, then `a-z`, `0-9` and single `-`, not at the end. For DISPLAY ONLY: it grants no right, and no module and no door decides
/// anything by it. A reader draws what it knows for a key and never shows the raw text; no value = no mark.
/// The module writes the key of the CORE kind (`core.ai`), never of a kind that extends it, or that actor would show no mark.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MarkKey(String);

impl MarkKey {
    /// The text of [`MarkKey::ai`].
    const AI: &'static str = "core.ai";

    /// An AI: the one key a module writes today.
    #[must_use]
    pub fn ai() -> Self {
        Self(Self::AI.to_owned())
    }
}

/// One part of a key, see [`MarkKey`].
fn part(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_lowercase())
        && !text.ends_with('-')
        && !text.contains("--")
        && text
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'))
}

impl CheckedName for MarkKey {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if text.len() > MARK_KEY_MAX {
            return Err(TypeProblem::TooLong);
        }
        match text.split_once('.') {
            Some((package, name)) if part(package) && part(name) => Ok(Self(text.to_owned())),
            _ => Err(TypeProblem::Character),
        }
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for MarkKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
