//! The key of one row of the table of known policies.
//!
//! Pattern: Value Object - one license, with at most one exception, in its printed SPDX form.

use std::fmt;

use crate::{LicenseName, LicenseProblem};

/// Pattern: Value Object - ONE license of an expression (`MIT`, `GPL-2.0-only WITH Classpath-exception-2.0`), as the
/// table of known policies keys its rows. Built only by reading an SPDX text, so a key is always well-formed.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LicenseKey {
    license: String,
    exception: Option<String>,
}

impl LicenseKey {
    /// The key of the single license written in `text`.
    ///
    /// # Errors
    /// `Syntax` / `Empty`: `text` is no SPDX expression; `NotOneLicense`: it joins several with `AND` or `OR`.
    pub fn parse(text: &str) -> Result<Self, LicenseProblem> {
        let name = LicenseName::parse(text)?;
        let mut keys = name.leaves();
        match (keys.next(), keys.next()) {
            (Some(only), None) => Ok(only),
            _ => Err(LicenseProblem::NotOneLicense),
        }
    }

    pub(crate) fn new(license: String, exception: Option<String>) -> Self {
        Self { license, exception }
    }

    /// The same license without its exception: the stricter row to fall back on when the exception has no row of its own.
    #[must_use]
    pub fn without_exception(&self) -> Option<Self> {
        self.exception.as_ref().map(|_| Self {
            license: self.license.clone(),
            exception: None,
        })
    }
}

impl fmt::Display for LicenseKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.exception {
            Some(exception) => write!(f, "{} WITH {exception}", self.license),
            None => f.write_str(&self.license),
        }
    }
}
