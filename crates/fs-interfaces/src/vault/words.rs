//! The words nobody but the vault door may name, and the one matcher that finds them.
//!
//! Pattern: Strategy - [`WordMatcher`] is the one question ("is this written word a refused vault word?"); [`VaultWords`] answers it from
//! the data list [`VAULT_REFUSED_WORDS`]. A form loader, a workflow check and a run check ask this matcher and never compare strings.

use super::word::VaultWord;

/// The refused words, as data (`data/vault-refused-words.txt`): one wire word per line, `#` starts a comment.
pub const VAULT_REFUSED_WORDS: &str = include_str!("../../data/vault-refused-words.txt");

/// Pattern: Strategy - turns a word as written anywhere into a refused [`VaultWord`], or none.
pub trait WordMatcher {
    /// The refused word `written` names, or `None` when it names none (whole words only, never a part of a longer word).
    fn refused(&self, written: &str) -> Option<VaultWord>;
}

/// Pattern: Strategy (standard) - folds case, `-`, `_` and camelCase, drops a leading `vault.`, and compares whole words with the list.
#[derive(Clone, Debug)]
pub struct VaultWords {
    list: Vec<VaultWord>,
}

impl VaultWords {
    /// The matcher over the shipped list [`VAULT_REFUSED_WORDS`].
    #[must_use]
    pub fn standard() -> Self {
        let list = VAULT_REFUSED_WORDS
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(VaultWord::wire)
            .collect();
        Self { list }
    }

    /// Every refused word, in list order.
    #[must_use]
    pub fn all(&self) -> &[VaultWord] {
        &self.list
    }
}

/// The word in its wire form: camelCase boundaries and `_` become `-`, all lowercase.
fn fold(part: &str) -> String {
    let mut out = String::with_capacity(part.len() + 2);
    let mut before_lower = false;
    for c in part.chars() {
        if c.is_uppercase() && before_lower {
            out.push('-');
        }
        before_lower = c.is_lowercase() || c.is_ascii_digit();
        if c == '_' {
            out.push('-');
        } else {
            out.extend(c.to_lowercase());
        }
    }
    out
}

impl WordMatcher for VaultWords {
    fn refused(&self, written: &str) -> Option<VaultWord> {
        let mut parts = written.split('.');
        let first = parts.next()?;
        let word = match parts.next() {
            None => first,
            Some(second) if fold(first) == "vault" && parts.next().is_none() => second,
            Some(_) => return None,
        };
        let wire = fold(word);
        self.list.iter().copied().find(|w| w.as_str() == wire)
    }
}
