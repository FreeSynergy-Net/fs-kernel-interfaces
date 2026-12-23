//! Whether the box "remember" may be offered for a key, as data a frontend draws.
//!
//! Pattern: Value object (a closed set of states of the offer; the one who knows the settings decides which one holds).

use fs_kernel_types::Text;

use crate::names::{ActionId, TextName};

/// Whether the box "remember" may be offered for a key.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Offer {
    /// Yes: the setting can be written by this actor.
    Yes {
        /// The name of the text of the setting's name: where it can be changed later.
        where_key: TextName,
        /// The ids of the actions that may be remembered (the words of the setting's list, without `ask`).
        words: Vec<ActionId>,
    },
    /// A lock holds the key; nobody changes it (the reason is the admin's).
    Locked {
        /// The reason as the admin wrote it.
        reason: Text,
    },
    /// Only a person may change it, and this answer does not come from one.
    HumanOnly,
    /// Nothing can be written here: no settings are connected (a state of the host, told once by a yellow line).
    Unavailable,
    /// The key is not a declared choice (not declared, or another kind): a mistake of the program that asks, not a state.
    Invalid,
}
