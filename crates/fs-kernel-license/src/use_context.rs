//! The facts around one use.
//!
//! Pattern: Value Object - what the caller knows about the use; a fact it does not know is absent, never guessed.

use fs_kernel_types::Utc;

use crate::{PersonProfileRef, Term};

/// Pattern: Value Object - the facts around one use of a thing: who acts (their profile), and, if known, when and for
/// which purpose. A constraint that needs a fact the context lacks answers not-yet, never yes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UseContext {
    actor: PersonProfileRef,
    at: Option<Utc>,
    purpose: Option<Term>,
}

impl UseContext {
    /// The use by `actor`, with no other fact known.
    #[must_use]
    pub fn by(actor: PersonProfileRef) -> Self {
        Self {
            actor,
            at: None,
            purpose: None,
        }
    }

    /// The same use at the time `at`.
    #[must_use]
    pub fn at(mut self, at: Utc) -> Self {
        self.at = Some(at);
        self
    }

    /// The same use for `purpose` (a vocabulary word).
    #[must_use]
    pub fn for_purpose(mut self, purpose: Term) -> Self {
        self.purpose = Some(purpose);
        self
    }

    /// The profile that acts.
    #[must_use]
    pub fn actor(&self) -> &PersonProfileRef {
        &self.actor
    }

    /// When, if known.
    #[must_use]
    pub fn when(&self) -> Option<Utc> {
        self.at
    }

    /// For which purpose, if known.
    #[must_use]
    pub fn purpose(&self) -> Option<&Term> {
        self.purpose.as_ref()
    }
}
