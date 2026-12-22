//! A claim: who said what about a license.
//!
//! Pattern: Value Object - who stated the license, when, where from, in which words (kept verbatim).

use fs_kernel_types::{Prose, Utc};

use crate::{Provenance, StatedBy};

/// Pattern: Value Object - a license statement as record content: where it came from, who stated it, when, and the
/// verbatim words (all languages inside the [`Prose`]; not a shared text object, it is a quotation).
#[derive(Clone, Debug, PartialEq)]
pub struct Claim {
    provenance: Provenance,
    stated_by: StatedBy,
    at: Utc,
    words: Prose,
}

impl Claim {
    /// The claim made `at` by `stated_by`, coming from `provenance`, in `words`.
    #[must_use]
    pub fn new(provenance: Provenance, stated_by: StatedBy, at: Utc, words: Prose) -> Self {
        Self {
            provenance,
            stated_by,
            at,
            words,
        }
    }

    /// Where the statement came from.
    #[must_use]
    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }

    /// Who stands behind it.
    #[must_use]
    pub fn stated_by(&self) -> &StatedBy {
        &self.stated_by
    }

    /// When it was stated.
    #[must_use]
    pub fn at(&self) -> Utc {
        self.at
    }

    /// The words, as they were written.
    #[must_use]
    pub fn words(&self) -> &Prose {
        &self.words
    }
}
