//! What a question may remember: the setting the answer becomes and which of the two save buttons is used.
//!
//! Pattern: Value objects. The key is a checked name (the facade's settings adapter turns it into its own setting key and back);
//! this crate knows no settings. Where the answer is written is the behaviour of the facade side, not here.

use fs_kernel_types::coded::Coded;

use crate::codes::NotificationCode;
use crate::names::{invalid, word_ok};

/// The longest key, in bytes.
const KEY_MAX: usize = 96;
/// The most words of a key (`program.tasks.look.contrast.deep`).
const KEY_WORDS_MAX: usize = 8;

/// The key of the setting an answer may become: words of `a-z`, `0-9`, `-` joined by `.` (at least two, at most 8, 96 bytes).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RememberKey(String);

impl RememberKey {
    /// A key.
    ///
    /// # Errors
    /// `name-invalid` (`what` = `key`) when it is not words joined by dots, or too long.
    pub fn new(text: &str) -> Result<Self, Coded<NotificationCode>> {
        let parts: Vec<&str> = text.split('.').collect();
        if text.len() > KEY_MAX
            || parts.len() < 2
            || parts.len() > KEY_WORDS_MAX
            || !parts.iter().all(|p| word_ok(p))
        {
            return Err(invalid("key", text));
        }
        Ok(Self(text.to_owned()))
    }

    /// The key as text, for the outer edge only (the settings adapter).
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Which of the two save buttons the answer is saved with.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RememberTarget {
    /// This program's profile only.
    ThisProgram,
    /// The person's general profile (the default of the draft: all programs).
    #[default]
    AllPrograms,
}

/// What a question may remember: the declared setting and where it is saved.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remember {
    /// The declared setting the answer may become. The ids of the actions are the words of its list.
    pub key: RememberKey,
    /// Where it is saved.
    pub target: RememberTarget,
}

impl Remember {
    /// Remember as `key`, saved where `target` says.
    #[must_use]
    pub fn new(key: RememberKey, target: RememberTarget) -> Self {
        Self { key, target }
    }
}
