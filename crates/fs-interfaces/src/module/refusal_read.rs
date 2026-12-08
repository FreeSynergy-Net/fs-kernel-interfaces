//! How a refusal is read: the methods that replace its 0.6 fields.
//!
//! Pattern: Facade over the old fields (Strangler Fig) - what they answer is checked on the way out.

use fs_kernel_decision::{ProblemKind, Status};

use super::{Conflict, NamedKind, Refusal, kinds};
use crate::object::Keyed;

impl Refusal {
    /// The kind of problem; its [`Keyed::key`] is the word.
    #[allow(deprecated)] // The readers are the replacement of the old fields.
    #[must_use]
    pub fn kind(&self) -> NamedKind {
        Self::read_kind(&self.kind, self.status).0
    }

    /// The status.
    #[must_use]
    pub fn status(&self) -> Status {
        self.kind().status()
    }

    /// Whether this is a refusal of `kind`: the same word AND the same status.
    #[must_use]
    pub fn is(&self, kind: &dyn ProblemKind) -> bool {
        let own = self.kind();
        own.key() == kind.key() && own.status() == kind.status()
    }

    /// A code or short text for people; empty for the words that say nothing.
    #[allow(deprecated)] // As `kind`.
    #[must_use]
    pub fn detail(&self) -> &str {
        if Self::read_kind(&self.kind, self.status).1 {
            &self.detail
        } else {
            ""
        }
    }

    /// At `conflict`: the details.
    #[allow(deprecated)] // As `kind`.
    #[must_use]
    pub fn clash(&self) -> Option<&Conflict> {
        self.conflict
            .as_ref()
            .filter(|_| self.kind() == *kinds::CONFLICT)
    }

    /// The details of a conflict, to be cut down before they leave (a right to change is not a right to see). Kind,
    /// status and detail stay as they are. It hands out whatever conflict is there, also one put on another kind
    /// through the old fields: cutting down may reach more than [`Refusal::clash`] shows, never less.
    #[allow(deprecated)] // As `kind`.
    pub fn clash_mut(&mut self) -> Option<&mut Conflict> {
        self.conflict.as_mut()
    }
}
