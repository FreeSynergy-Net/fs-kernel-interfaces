//! One word of the vault, in its wire form.
//!
//! Pattern: Value Object - a word is made only from the data list or from a [`VaultAction`](super::VaultAction); never from a free string.

/// Pattern: Value Object - a vault word as it stands on the wire: lowercase, parts joined by `-` (`show-once`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VaultWord(&'static str);

impl VaultWord {
    /// Made only inside the crate, from static data (the refused list, the action table).
    pub(super) const fn wire(word: &'static str) -> Self {
        Self(word)
    }

    /// The wire word.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        self.0
    }
}

impl std::fmt::Display for VaultWord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
