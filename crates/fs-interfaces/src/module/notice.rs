//! Why a page is empty although nothing failed: a kind and the NAME of a shared text.
//!
//! Pattern: Value Object - read through methods; the text is referred to by name (define once, CLAUDE.md §7a.8), never sent as a sentence.

use fs_kernel_decision::ReasonCode;
use fs_kernel_types::ObjectName;
use fs_kernel_types::contract_name::CheckedName;

use super::{NamedKind, kinds};
use crate::object::Keyed;

/// The name of the shared text a frontend shows for `not-set-up-yet`. The text itself lives in the common set of texts.
const NOT_SET_UP_YET_TEXT: &str = "common.not-set-up-yet";

/// Pattern: Value Object - the notice of a page: the kind of the situation (`not-set-up-yet`) and the name of the shared text
/// a frontend shows (`common.not-set-up-yet`). A frontend keys on the kind, never on the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    kind: ReasonCode,
    text: ObjectName,
}

impl Notice {
    /// A notice of `kind` with the shared text `text`.
    ///
    /// # Panics
    /// Never for a kind of the registry (its word is well formed, a test holds that).
    #[must_use]
    pub fn new(kind: &NamedKind, text: ObjectName) -> Self {
        Self {
            kind: ReasonCode::parse(kind.key())
                .expect("a kind of the registry has a well formed word"),
            text,
        }
    }

    /// The module waits for "me": kind `not-set-up-yet`, text `common.not-set-up-yet`.
    ///
    /// # Panics
    /// Never: the name is a literal that a test parses.
    #[must_use]
    pub fn not_set_up_yet() -> Self {
        Self::new(
            kinds::NOT_SET_UP_YET,
            ObjectName::parse(NOT_SET_UP_YET_TEXT).expect("the literal is a well formed name"),
        )
    }

    /// The notice as it arrived from the wire; `None` when either word is not well formed (tolerant reader: no notice).
    #[must_use]
    pub fn from_wire(kind: &str, text: &str) -> Option<Self> {
        Some(Self {
            kind: ReasonCode::parse(kind).ok()?,
            text: ObjectName::parse(text).ok()?,
        })
    }

    /// Is this a notice of `kind`? (Tell, don't ask: a frontend asks `says(kinds::NOT_SET_UP_YET)`.)
    #[must_use]
    pub fn says(&self, kind: &NamedKind) -> bool {
        self.kind.as_str() == kind.key()
    }

    /// The kind word, for the wire.
    #[must_use]
    pub fn kind(&self) -> &ReasonCode {
        &self.kind
    }

    /// The name of the shared text.
    #[must_use]
    pub fn text(&self) -> &ObjectName {
        &self.text
    }
}
