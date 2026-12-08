//! A no as it leaves: the edge form of every reason.
//!
//! Pattern: Result Object - built from a [`Why`] (or read from the wire), never filled field by field: what a refusal
//! says cannot be pulled apart afterwards. Its wire shape (`type`, `status`, `detail`, conflict) is unchanged.

use fs_kernel_decision::{Needed, Pending, ProblemKind, Status, Why};
use fs_types::contract_name::CheckedName;

use super::{Conflict, NamedKind, kinds};
use crate::object::Keyed;

/// The most missing things a `not-yet` names; the hint is a hint, not a list.
const HINTS_MAX: usize = 16;

/// Pattern: Result Object - a refusal as a value: `form-source-<kind>` with a status, never a foreign sentence.
///
/// The fields are private and there is no `Default`: every refusal has a well-formed kind and a status of 400 to 599.
/// Whatever does not (a [`ProblemKind`] with a broken key, a half-filled wire answer) is `internal` 500 with NOTHING of
/// what it carried - fail closed, decided here once.
///
/// ```compile_fail
/// let mut no = fs_interfaces::module::Refusal::forbidden("why");
/// no.status = fs_interfaces::decision::Status::fixed(404);
/// ```
///
/// ```compile_fail
/// let no = fs_interfaces::module::Refusal::default();
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    kind: NamedKind,
    detail: String,
    conflict: Option<Conflict>,
}

impl Refusal {
    /// The refusal of `why`: its kind and status, and its code as the detail.
    #[must_use]
    pub fn of(why: &dyn Why) -> Self {
        Self::saying(why, why.code().as_str())
    }

    /// The refusal of `why` with `detail` (a code or short text for people) in place of the code of the reason.
    #[must_use]
    pub fn saying(why: &dyn Why, detail: &str) -> Self {
        let kind = why.kind();
        // Asked once: what is checked is what is kept.
        Self::checked(kind.key(), kind.status().code(), detail, None)
    }

    /// The refusal as it arrived from the wire (or from another process): the ONE way in for text and numbers.
    #[must_use]
    pub fn from_wire(word: &str, status: u16, detail: &str, conflict: Option<Conflict>) -> Self {
        Self::checked(word, status, detail, conflict)
    }

    fn checked(word: &str, status: u16, detail: &str, conflict: Option<Conflict>) -> Self {
        match NamedKind::read(word, status) {
            Some(kind) => Self {
                kind,
                detail: detail.into(),
                conflict,
            },
            None => Self {
                kind: kinds::INTERNAL.clone(),
                detail: String::new(),
                conflict: None,
            },
        }
    }

    /// `form-source-conflict` 409 with the typed conflict.
    #[must_use]
    pub fn conflict(detail: &str, conflict: Conflict) -> Self {
        Self {
            conflict: Some(conflict),
            ..Self::saying(&kinds::CONFLICT, detail)
        }
    }

    /// `form-source-not-yet` 409: nothing was done, ask again. The detail is the hint, words joined by `,`: a missing
    /// key as written, a missing kind as `kind:<KindName>`, then `until:<milliseconds since the epoch>`.
    #[must_use]
    pub fn not_yet(pending: &Pending) -> Self {
        let (until, missing) = pending.wake();
        let hints: Vec<String> = missing
            .iter()
            .take(HINTS_MAX)
            .map(hint)
            .chain(until.map(|at| format!("until:{}", at.millis())))
            .collect();
        Self::saying(&kinds::NOT_YET, &hints.join(","))
    }

    /// `form-source-unknown-scope` 404: the module does not know the scope (see
    /// [`ModuleRead::resolve_scope`](super::ModuleRead::resolve_scope)).
    #[must_use]
    pub fn unknown_scope(detail: &str) -> Self {
        Self::saying(&kinds::UNKNOWN_SCOPE, detail)
    }

    /// `form-source-step-reused` 422: the `step` key was already used for another request (or by another sender); nothing was
    /// written. Pattern: Idempotent Receiver with request fingerprint; 422 because the payload differs (409 is for "still running").
    #[must_use]
    pub fn step_reused(detail: &str) -> Self {
        Self::saying(&kinds::STEP_REUSED, detail)
    }

    /// `form-source-forbidden` 403 for a rules `Deny`.
    #[must_use]
    pub fn forbidden(reason: &str) -> Self {
        Self::saying(&kinds::FORBIDDEN, reason)
    }

    /// The kind of problem; its [`Keyed::key`] is the word.
    #[must_use]
    pub fn kind(&self) -> &NamedKind {
        &self.kind
    }

    /// The status.
    #[must_use]
    pub fn status(&self) -> Status {
        self.kind.status()
    }

    /// Whether this is a refusal of `kind`: the same word AND the same status.
    #[must_use]
    pub fn is(&self, kind: &dyn ProblemKind) -> bool {
        self.kind.key() == kind.key() && self.status() == kind.status()
    }

    /// A code or short text for people.
    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }

    /// At `conflict`: the details.
    #[must_use]
    pub fn clash(&self) -> Option<&Conflict> {
        self.conflict.as_ref()
    }

    /// The details of a conflict, to be cut down before they leave (a right to change is not a right to see). Kind,
    /// status and detail stay as they are.
    pub fn clash_mut(&mut self) -> Option<&mut Conflict> {
        self.conflict.as_mut()
    }
}

/// One missing thing as a word of the hint. `:` is in neither form of a name, so the two cannot be taken for each other.
fn hint(needed: &Needed) -> String {
    let key = needed.key().map(|key| key.as_str().to_owned());
    let kind = needed.kind().map(|kind| format!("kind:{}", kind.as_str()));
    key.or(kind).unwrap_or_default()
}
