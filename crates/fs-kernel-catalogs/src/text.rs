//! Pattern: Value object – one text in every language the catalog carries it in.

use std::collections::BTreeMap;

/// A text by language tag (BCP 47: `de`, `pt-BR`); the entry under the empty tag is the untranslated text of the
/// standard. The catalog carries ALL languages – which one a person reads is their setting, asked here, so no reader
/// picks a language while reading a file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Text(BTreeMap<String, String>);

impl Text {
    /// A text that exists only untranslated.
    #[must_use]
    pub fn plain(text: &str) -> Self {
        let mut all = Self::default();
        all.set("", text);
        all
    }

    /// Sets the text of one language (`""` = untranslated).
    pub fn set(&mut self, language: &str, text: &str) {
        self.0.insert(language.to_owned(), text.to_owned());
    }

    /// The text for a person: the first of `wanted` (most wanted first) that exists, also by its main language
    /// (`pt-BR` falls back to `pt`), then the untranslated text; `""` when there is none at all.
    #[must_use]
    pub fn pick(&self, wanted: &[&str]) -> &str {
        wanted
            .iter()
            .flat_map(|tag| [*tag, tag.split('-').next().unwrap_or(tag)])
            .find_map(|tag| self.0.get(tag))
            .or_else(|| self.0.get(""))
            .map_or("", String::as_str)
    }

    /// The languages it exists in, in order (`""` first when present).
    pub fn languages(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }

    /// True when there is no text in any language.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
