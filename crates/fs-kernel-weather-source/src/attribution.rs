//! Who must be named when a forecast is shown.
//!
//! Pattern: Value Object - a licence key and a credit line, so showing the credit is the program's duty, never an afterthought.

use fs_kernel_license::LicenseKey;
use fs_kernel_types::Prose;

/// Pattern: Value Object - the licence of a source's data (a checked SPDX key, never a copied text) and the credit line to
/// show with it (a text with all its languages).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attribution {
    license: LicenseKey,
    credit: Prose,
}

impl Attribution {
    /// The attribution of data under `license`, credited as `credit`.
    #[must_use]
    pub fn new(license: LicenseKey, credit: Prose) -> Self {
        Self { license, credit }
    }

    /// The licence of the data.
    #[must_use]
    pub fn license(&self) -> &LicenseKey {
        &self.license
    }

    /// The credit line to show.
    #[must_use]
    pub fn credit(&self) -> &Prose {
        &self.credit
    }
}
