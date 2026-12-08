//! A no as it leaves: the edge form of every reason.
//!
//! Pattern: Result Object - built from a [`Why`] (or read from the wire) and read through methods. Strangler Fig: the
//! new ways ([`Refusal::saying`], [`Refusal::from_wire`], [`Refusal::not_yet`] and the readers) check what they are
//! given and what they answer; the 0.6 fields stay beside them, deprecated, until 0.7.0 removes them. The wire shape
//! (`type`, `status`, `detail`, conflict) is unchanged.

use fs_kernel_decision::{Needed, Pending, ProblemKind, Why};
use fs_types::contract_name::CheckedName;

use super::{Conflict, NamedKind, kinds};
use crate::object::Keyed;

/// The most missing things a `not-yet` names; the hint is a hint, not a list.
const HINTS_MAX: usize = 16;

/// Pattern: Result Object - a refusal as a value: `form-source-<kind>` with a status, never a foreign sentence.
///
/// Build it from a reason ([`Refusal::saying`]) or from the wire ([`Refusal::from_wire`]) and read it with
/// [`Refusal::kind`], [`Refusal::status`], [`Refusal::detail`] and [`Refusal::clash`]. Those readers hold the rules
/// even for a refusal built the old way: what is half-filled reads as `internal` 500 with NOTHING of what it carried,
/// and `internal`, every 500 and `not-shown` never carry anything - fail closed, decided here once.
///
/// `Default` is deprecated since 0.6.4 (Rust cannot mark a derived impl): it makes a half-filled refusal, and 0.7.0
/// removes it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Refusal {
    /// The kind (`forbidden`, `conflict`, ...).
    #[deprecated(
        since = "0.6.4",
        note = "read `Refusal::kind()`; build with `saying` or `from_wire`"
    )]
    pub kind: String,
    /// The HTTP-like status (403, 409, ...).
    #[deprecated(
        since = "0.6.4",
        note = "read `Refusal::status()`; build with `saying` or `from_wire`"
    )]
    pub status: u16,
    /// A code or short text for people.
    #[deprecated(
        since = "0.6.4",
        note = "read `Refusal::detail()`; build with `saying` or `from_wire`"
    )]
    pub detail: String,
    /// At `conflict`: the details.
    #[deprecated(
        since = "0.6.4",
        note = "read `Refusal::clash()` or `clash_mut()`; build with `Refusal::conflict`"
    )]
    pub conflict: Option<Conflict>,
}

impl Refusal {
    /// The refusal of `why`: its kind and status, with `detail` (a code or short text for people; for the code of the
    /// reason pass `why.code().as_str()`). `not-shown`, `internal` and every 500 drop the detail: those words say
    /// nothing. A kind whose word or status is not well formed is `internal` 500.
    #[must_use]
    pub fn saying(why: &dyn Why, detail: &str) -> Self {
        let kind = why.kind();
        // Asked once: what is checked is what is kept.
        Self::checked(kind.key(), kind.status().code(), detail, None)
    }

    /// The refusal as it arrived from the wire (or from another process): the checked way in for text and numbers.
    /// `not-shown`, `internal` and every 500 drop detail and conflict; a conflict stays only on `conflict` 409.
    #[must_use]
    pub fn from_wire(word: &str, status: u16, detail: &str, conflict: Option<Conflict>) -> Self {
        Self::checked(word, status, detail, conflict)
    }

    /// `form-source-not-yet` 409: nothing was done, ask again. The detail is the hint, words joined by `,`: a missing
    /// key as written, a missing kind as `kind:<KindName>`, then `until:<milliseconds since the epoch>`.
    /// A [`NeedKey`](fs_kernel_decision::NeedKey) is vocabulary, never a record id or a value: the hint may reach a caller.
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

    /// THE one place the rules are written. Two words promise to say nothing: `not-shown` (with any status) is
    /// `not-shown` 403, and `internal` or anything with status 500 is `internal` 500, as is what is half-filled.
    /// The second value says whether the kind may carry a detail.
    pub(super) fn read_kind(word: &str, status: u16) -> (NamedKind, bool) {
        if word == kinds::NOT_SHOWN.key() {
            return (kinds::NOT_SHOWN.clone(), false);
        }
        match NamedKind::read(word, status) {
            Some(kind)
                if kind.key() != kinds::INTERNAL.key()
                    && kind.status() != kinds::INTERNAL.status() =>
            {
                (kind, true)
            }
            _ => (kinds::INTERNAL.clone(), false),
        }
    }

    #[allow(deprecated)] // The one checked way into the old fields.
    fn checked(word: &str, status: u16, detail: &str, conflict: Option<Conflict>) -> Self {
        let (kind, speaks) = Self::read_kind(word, status);
        Self {
            conflict: conflict.filter(|_| kind == *kinds::CONFLICT),
            detail: if speaks { detail.into() } else { String::new() },
            kind: kind.key().into(),
            status: kind.status().code(),
        }
    }

    /// `form-source-<kind>` with a status and a code or short text; no conflict. Public so other contracts
    /// (`fs-kernel-scene-stage`) build their refusals on it instead of filling the fields by hand.
    #[allow(deprecated)] // The unchecked 0.6 constructor fills the old fields; behaviour unchanged.
    #[must_use]
    pub fn of(kind: &str, status: u16, detail: &str) -> Self {
        Self {
            kind: kind.into(),
            status,
            detail: detail.into(),
            conflict: None,
        }
    }

    /// `form-source-conflict` 409 with the typed conflict.
    #[allow(deprecated)] // As `of`.
    #[must_use]
    pub fn conflict(detail: &str, conflict: Conflict) -> Self {
        Self {
            conflict: Some(conflict),
            ..Self::of("conflict", 409, detail)
        }
    }

    /// `form-source-unknown-scope` 404: the module does not know the scope (see
    /// [`ModuleRead::resolve_scope`](super::ModuleRead::resolve_scope)).
    #[must_use]
    pub fn unknown_scope(detail: &str) -> Self {
        Self::of("unknown-scope", 404, detail)
    }

    /// `form-source-step-reused` 422: the `step` key was already used for another request (or by another sender); nothing was
    /// written. Pattern: Idempotent Receiver with request fingerprint; 422 because the payload differs (409 is for "still running").
    #[must_use]
    pub fn step_reused(detail: &str) -> Self {
        Self::of("step-reused", 422, detail)
    }

    /// `form-source-forbidden` 403 for a rules `Deny`.
    #[must_use]
    pub fn forbidden(reason: &str) -> Self {
        Self::of("forbidden", 403, reason)
    }

    /// The refusal as it may LEAVE the door: one with an empty kind or a status outside 400-599 (a
    /// `Refusal::default()`, a half-filled one) says nothing a caller may rely on, so it leaves as `internal` 500, with
    /// nothing of what it carried. Every other refusal is unchanged.
    #[deprecated(
        since = "0.6.4",
        note = "build with `Refusal::saying` or `Refusal::from_wire`, which check; a door exit keeps this call until the unchecked ways are gone (0.7.0)"
    )]
    #[allow(deprecated)] // The old check reads the old fields; it goes with them.
    #[must_use]
    pub fn or_internal(self) -> Self {
        if self.kind.trim().is_empty() || !(400..=599).contains(&self.status) {
            return Self::of("internal", 500, "");
        }
        self
    }
}

/// One missing thing as a word of the hint. `:` is in neither form of a name, so the two cannot be taken for each other.
fn hint(needed: &Needed) -> String {
    let key = needed.key().map(|key| key.as_str().to_owned());
    let kind = needed.kind().map(|kind| format!("kind:{}", kind.as_str()));
    key.or(kind).unwrap_or_default()
}
