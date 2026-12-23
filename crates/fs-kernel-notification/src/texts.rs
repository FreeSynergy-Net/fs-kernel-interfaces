//! The NAMES of the texts of the notices the facade tells (the line after a remembered answer, the yellow line when remembering is
//! not possible), and the id of their button. The sentences are the texts of the components; nothing is worded here.
//!
//! Pattern: Value object (a closed set of names fixed by the standard; the texts exist in the components' text files).

use crate::names::{ActionId, TextName};

/// A text the facade tells about on its own.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NoticeText {
    /// The yellow line when no settings are connected.
    RememberUnavailable,
    /// The line after a remembered answer (names the setting and the choice).
    Remembered,
    /// The same when the names cannot be said (no texts handed over).
    RememberedPlain,
    /// The warning when writing the answer failed.
    RememberFailed,
    /// The label of the button of these lines (it opens the setting).
    SettingsButton,
}

impl NoticeText {
    /// Every notice text, in the order of the enum.
    pub const ALL: [Self; 5] = [
        Self::RememberUnavailable,
        Self::Remembered,
        Self::RememberedPlain,
        Self::RememberFailed,
        Self::SettingsButton,
    ];

    /// The name of the text.
    ///
    /// # Panics
    /// Never: the names are fixed text that a test parses.
    #[must_use]
    pub fn name(self) -> TextName {
        let text = match self {
            Self::RememberUnavailable => "notification-notice-remember-unavailable",
            Self::Remembered => "notification-notice-remembered",
            Self::RememberedPlain => "notification-notice-remembered-plain",
            Self::RememberFailed => "notification-notice-remember-failed",
            Self::SettingsButton => "notification-action-settings",
        };
        TextName::new(text).expect("a fixed text name")
    }
}

/// The id of the button of the notice lines: the frontend opens the setting the line is about.
///
/// # Panics
/// Never: the id is fixed text that a test parses.
#[must_use]
pub fn settings_action() -> ActionId {
    ActionId::new("settings").expect("a fixed action id")
}
