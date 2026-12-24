//! Why a text is no [`ModuleCatalog`](super::ModuleCatalog): a fixed code and the path of the field.
//!
//! Pattern: Value Object (codes only: the refusal never repeats the refused text, which may hold anything).

/// One refusal of [`ModuleCatalog::parse`](super::ModuleCatalog::parse): a fixed `code` and the `path` of the field it is about (`commands[2].params[0].min`; empty = the whole text).
///
/// The codes: `catalog-not-json`, `catalog-not-object`, `catalog-missing-key`, `catalog-wrong-type`, `catalog-unknown-key`,
/// `catalog-bad-value`, `catalog-version-unknown`, `catalog-both-limits`, `catalog-bad-forms-ref`, `catalog-old-inline-help`, `catalog-grant-unknown-field`, `catalog-grant-not-person-field`, `catalog-grant-unknown-gain`; and from `ModuleCatalog::check_value_kinds` (the install check, never from `parse`): `catalog-of-no-graph`, `catalog-of-unknown-kind`, `catalog-of-basic-mismatch`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogProblem {
    /// What is wrong.
    pub code: &'static str,
    /// Where: the path of the field, never its value.
    pub path: String,
}

impl CatalogProblem {
    pub(crate) fn new(code: &'static str, path: impl Into<String>) -> Self {
        Self {
            code,
            path: path.into(),
        }
    }

    /// The first segment of the path (`commands` for `commands[2].params[0].min`, `catalog_version` for that key); empty for a problem about the
    /// whole text. A stable name for a reader that sorts problems by the top-level field.
    #[must_use]
    pub fn field(&self) -> &str {
        self.path.split(['.', '[']).next().unwrap_or_default()
    }
}

impl std::fmt::Display for CatalogProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.path.is_empty() {
            f.write_str(self.code)
        } else {
            write!(f, "{} at `{}`", self.code, self.path)
        }
    }
}

impl std::error::Error for CatalogProblem {}
