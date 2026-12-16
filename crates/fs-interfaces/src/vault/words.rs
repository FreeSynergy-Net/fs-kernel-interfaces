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

/// Pattern: Strategy (standard) - compares the letters only (case, `-`, `_` and camelCase dropped; see `key`), after dropping ONE leading
/// `vault.`, whole words against the list.
///
/// Limit, on purpose: a word is asked as ONE text. `a.lease` and `vault.vault.lease` match nothing; a caller that has a dotted path
/// (forms V8) checks each dot part itself. An empty text matches nothing.
#[derive(Clone, Debug)]
pub struct VaultWords {
    list: Vec<(String, VaultWord)>,
}

impl VaultWords {
    /// The matcher over the shipped list [`VAULT_REFUSED_WORDS`].
    #[must_use]
    pub fn standard() -> Self {
        let list = VAULT_REFUSED_WORDS
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(|l| (key(l), VaultWord::wire(l)))
            .collect();
        Self { list }
    }

    /// Every refused word, in list order.
    #[must_use]
    pub fn all(&self) -> Vec<VaultWord> {
        self.list.iter().map(|(_, w)| *w).collect()
    }
}

/// The letters of a word and nothing else, lowercase: `-`, `_` and camelCase boundaries all vanish, so `showOnce`, `Show_Once`,
/// `SHOW-ONCE` and `SHOWONCE` give the same key. Whole words only: the key of a longer word differs. A space is NOT a separator
/// (`Show Once` has a different key and is not matched).
fn key(part: &str) -> String {
    part.chars()
        .filter(|c| *c != '-' && *c != '_')
        .flat_map(char::to_lowercase)
        .collect()
}

impl WordMatcher for VaultWords {
    fn refused(&self, written: &str) -> Option<VaultWord> {
        let mut parts = written.split('.');
        let first = parts.next()?;
        let word = match parts.next() {
            None => first,
            Some(second) if key(first) == "vault" && parts.next().is_none() => second,
            Some(_) => return None,
        };
        let asked = key(word);
        self.list.iter().find(|(k, _)| *k == asked).map(|(_, w)| *w)
    }
}
