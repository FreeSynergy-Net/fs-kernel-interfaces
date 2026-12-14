//! What a yes stands on.
//!
//! Pattern: Value Object over a closed set - the license, or an override claim.

use crate::{Claim, LicenseName};

/// Pattern: Value Object over a closed set - what an answer stands on: the license (by name, if it has one) or one
/// person's override claim.
#[derive(Clone, Debug, PartialEq)]
pub enum Basis {
    /// The license; `None` for a license without a name (an unstated one, or a combination of several).
    License(Option<LicenseName>),
    /// An override claim of the person who asked.
    Override(Claim),
}
