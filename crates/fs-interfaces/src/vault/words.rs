//! The words nobody but the vault door may name, and the one matcher that finds them.
//!
//! Pattern: Strategy - [`WordMatcher`] is the one question ("is this written word a refused vault word?"); [`VaultWords`] answers it from
//! the data list [`VAULT_REFUSED_WORDS`]. A form loader, a workflow check and a run check ask this matcher and never compare strings.

use super::word::VaultWord;

/// The refused words, as data (`data/vault-refused-words.txt`): one wire word per line, `#` starts a comment.
pub const VAULT_REFUSED_WORDS: &str = include_str!("../../data/vault-refused-words.txt");

/// Pattern: Strategy - turns a word as written anywhere into a refused [`VaultWord`], or none.
///
/// A caller (forms V8, a workflow check, a run check) calls ONLY [`WordMatcher::refuses`]; `refused_part` is the helper behind it.
pub trait WordMatcher {
    /// The refused word ONE dot-free part names, or `None` (whole words only, never a part of a longer word). No dot handling here.
    fn refused_part(&self, part: &str) -> Option<VaultWord>;

    /// The refused word the WHOLE written text names: the text is split at `.`, `:` and `/`, one leading `vault` part is dropped, then
    /// the first refused word in ANY part is returned (`a.lease`, `vault:lease`, `vault/lease`, `vault.vault.lease` and `x.show_once.y`
    /// are refused; `lease-time` and `a.leasing` are not). Empty parts (`.lease`, `lease.`, `a..lease`) are skipped, never an error.
    fn refuses(&self, written: &str) -> Option<VaultWord> {
        let mut parts: Vec<&str> = written.split(['.', ':', '/']).collect();
        if parts.len() > 1 && key(parts[0]) == "vault" {
            parts.remove(0);
        }
        parts
            .into_iter()
            .filter(|p| !p.is_empty())
            .find_map(|p| self.refused_part(p))
    }
}

/// Pattern: Strategy (standard) - compares letters and digits only (case, spaces, invisible marks, punctuation and camelCase dropped; see `key`), whole words against the
/// list, part by part (see [`WordMatcher::refuses`]). An empty text matches nothing.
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

/// The letters and digits of a word and nothing else, lowercase: spaces, `-`, `_`, invisible characters (zero-width space, joiners),
/// punctuation and camelCase boundaries all vanish, so `showOnce`, `Show_Once`, `SHOW-ONCE`, `Show Once` and `SHOWONCE` give the same
/// key. Whole words only: the key of a longer word differs. Fails closed: padding or an invisible mark never hides a refused word.
fn key(part: &str) -> String {
    part.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

impl WordMatcher for VaultWords {
    fn refused_part(&self, part: &str) -> Option<VaultWord> {
        let asked = key(part);
        self.list.iter().find(|(k, _)| *k == asked).map(|(_, w)| *w)
    }
}
