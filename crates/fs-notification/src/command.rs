//! The three commands `notification.tell`, `notification.ask`, `notification.close`: their KEYS, as data, so a menu, the palette,
//! MCP, the command line and a block of a workflow all name the same thing (ADR 0106 point 3). The description of a command (ids,
//! parameters, result) and the running of it are the components' and the facade's business, not this crate's.
//!
//! Pattern: Value object (a closed set fixed by the standard: exactly these three commands; a fourth is a new standard step).

use fs_kernel_types::contract_name::{CheckedName, CommandKey};

/// One of the three commands of the notification standard.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotificationCommand {
    /// Shows a message.
    Tell,
    /// Shows a question.
    Ask,
    /// Closes a notification.
    Close,
}

impl NotificationCommand {
    /// Every command, in the order of the enum.
    pub const ALL: [Self; 3] = [Self::Tell, Self::Ask, Self::Close];

    /// The key of the command (`notification.tell`, `notification.ask`, `notification.close`).
    ///
    /// # Panics
    /// Never: the three keys are fixed text that a test parses.
    #[must_use]
    pub fn key(self) -> CommandKey {
        let text = match self {
            Self::Tell => "notification.tell",
            Self::Ask => "notification.ask",
            Self::Close => "notification.close",
        };
        CommandKey::parse(text).expect("a fixed command key")
    }

    /// The command with this key, if it is one of the three.
    #[must_use]
    pub fn from_key(key: &CommandKey) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.key() == *key)
    }
}
