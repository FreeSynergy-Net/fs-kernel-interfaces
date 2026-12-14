//! Who stated a claim.
//!
//! Pattern: Value Object over a closed set - a person's profile, or the source itself; never an anchor.

use crate::PersonProfileRef;

/// Pattern: Value Object over a closed set - who stands behind a claim: a person (their profile, never their account) or
/// the source itself, when the words came with the data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StatedBy {
    /// A person, by the profile they showed.
    Person(PersonProfileRef),
    /// The place the data came from said it (the claim's provenance names the place).
    TheSource,
}
