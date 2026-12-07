//! Pattern: Value object – one value in every language the catalog carries it in.
//!
//! No text type of its own: the values are the checked basic types of `fs-types` ([`fs_types::Text`]: one line, NFC,
//! no control characters, bounded; [`fs_types::MultilineText`]) and the key is a checked [`Language`] (BCP 47). A
//! text out of a source's file passes that door once, in the reader; what the door refuses is reported as skipped,
//! never shown.

use fs_types::{BasicValue, Language, MultilineText, Text};

/// A value by language; the entry without a language is the untranslated one of the standard. The catalog carries
/// ALL languages – which one a person reads is their setting, asked here, so no reader picks a language while
/// reading a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Translated<V>(Vec<(Option<Language>, V)>);

/// One line in every language (a title, a summary, a caption).
pub type Line = Translated<Text>;
/// A longer text in every language (a description, release notes).
pub type Prose = Translated<MultilineText>;

impl<V> Default for Translated<V> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<V> Translated<V> {
    /// A value that exists only untranslated.
    #[must_use]
    pub fn plain(value: V) -> Self {
        Self(vec![(None, value)])
    }

    /// Sets the value of one language (`None` = untranslated); a second value for the same language replaces the first.
    pub fn set(&mut self, language: Option<Language>, value: V) {
        match self.0.iter_mut().find(|(l, _)| *l == language) {
            Some(slot) => slot.1 = value,
            None => self.0.push((language, value)),
        }
    }

    /// The value for a person: the first of `wanted` (most wanted first) that exists, also by its main language
    /// (`pt-BR` falls back to `pt`), then the untranslated one; `None` when there is none at all.
    #[must_use]
    pub fn pick(&self, wanted: &[Language]) -> Option<&V> {
        let exact = |tag: &str| {
            self.0
                .iter()
                .find(|(l, _)| l.as_ref().is_some_and(|l| l.canonical() == tag))
                .map(|(_, v)| v)
        };
        wanted
            .iter()
            .map(BasicValue::canonical)
            .find_map(|tag| exact(&tag).or_else(|| exact(tag.split('-').next().unwrap_or(&tag))))
            .or_else(|| self.0.iter().find(|(l, _)| l.is_none()).map(|(_, v)| v))
    }

    /// The languages it exists in, in the order they were set (`None` = untranslated).
    pub fn languages(&self) -> impl Iterator<Item = Option<&Language>> {
        self.0.iter().map(|(l, _)| l.as_ref())
    }

    /// True when there is no value in any language.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
