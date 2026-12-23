//! The version of the catalog SHAPE (`catalog_version`), apart from the module's own version and from `contract_version`.
//!
//! Pattern: Value Object (+ Registry of the known shapes: a reader refuses a shape it does not know, fail closed). Every new key of the
//! catalog is a new `catalog_version`, released with the reader that knows it.

use super::problem::CatalogProblem;
use fs_kernel_catalogs::software::Version;

/// The shape versions this reader knows, newest last. Data, not a level enum: a new shape adds a word here and nowhere else.
const KNOWN: &[&str] = &["1.0.0"];

/// A known shape version `x.y.z` of a catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogVersion(Version);

impl CatalogVersion {
    /// The newest shape this reader knows (what a writer writes).
    ///
    /// # Panics
    /// Never: the list of known shapes is not empty and holds only plain versions (a test row keeps it so).
    #[must_use]
    pub fn current() -> Self {
        let word = KNOWN.last().expect("a known shape");
        Self(Version::parse(word).expect("a plain version"))
    }

    /// Reads `text` once; `path` names the field in a refusal.
    ///
    /// # Errors
    /// `catalog-bad-value` when `text` is no plain `x.y.z`; `catalog-version-unknown` when it is one this reader does not know.
    pub(crate) fn read(text: &str, path: &str) -> Result<Self, CatalogProblem> {
        let version = Version::parse(text)
            .filter(|v| v.3.is_none() && !text.contains(['-', '~']))
            .ok_or_else(|| CatalogProblem::new("catalog-bad-value", path))?;
        if KNOWN.contains(&text) {
            Ok(Self(version))
        } else {
            Err(CatalogProblem::new("catalog-version-unknown", path))
        }
    }

    /// The version as the one `Version` object.
    #[must_use]
    pub fn version(&self) -> &Version {
        &self.0
    }
}

impl std::fmt::Display for CatalogVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
