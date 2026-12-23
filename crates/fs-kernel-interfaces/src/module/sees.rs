//! A parameter of a command that names an object the caller must be able to see.
//!
//! Pattern: Value Object - one declared fact of a command ([`CommandFacts::sees`](super::CommandFacts)): the wrapper
//! of the RECEIVING module reads it and redeems the proof of exactly this parameter before the module is asked
//! (`object::proof`, rule 9). A module never gets a proof and never redeems one itself.

/// Pattern: Value Object - "the value of `param` is the id of an object; its kind stands in the argument `kind_in`".
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Sees {
    /// The parameter that carries the id of the object.
    pub param: String,
    /// The parameter of the same command that carries the KIND of that object (an id names no kind).
    pub kind_in: String,
}

impl Sees {
    /// `param` names an object whose kind stands in `kind_in`.
    #[must_use]
    pub fn new(param: &str, kind_in: &str) -> Self {
        Self {
            param: param.into(),
            kind_in: kind_in.into(),
        }
    }

    /// Why this is no usable fact, if it is none: an empty name, or a parameter that would name its own kind.
    #[must_use]
    pub(super) fn fault(&self) -> Option<&'static str> {
        if self.param.trim().is_empty() || self.kind_in.trim().is_empty() {
            Some("declares `sees` with an empty parameter name")
        } else if self.param == self.kind_in {
            Some("declares a `sees` parameter that names itself as its kind")
        } else {
            None
        }
    }
}
