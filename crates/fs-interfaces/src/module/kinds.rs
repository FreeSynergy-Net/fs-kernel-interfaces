//! The kinds of problem the contracts of this workspace refuse with, and their registry.
//!
//! Pattern: Registry - one constant per kind; a module or a door adds its own [`NamedKind`] (or its own
//! [`ProblemKind`] object) in its own file and registers it beside these.

use fs_kernel_decision::{ConditionHeld, ProblemKind};

use super::NamedKind;
use crate::object::Registry;

macro_rules! kinds {
    ($($(#[$doc:meta])* $name:ident = $word:expr, $status:literal;)*) => {
        $($(#[$doc])* pub const $name: &NamedKind = &NamedKind::fixed($word, $status);)*
        /// Every constant of this file that is registered, in the order written.
        const LISTED: &[&NamedKind] = &[$($name),*];
    };
}

kinds! {
    /// 400: a request that cannot be read as asked.
    BAD_ARGUMENTS = "bad-arguments", 400;
    /// 400: a proof asked for a word that cannot be proven.
    UNPROVABLE_WORD = "unprovable-word", 400;
    /// 403: not allowed.
    FORBIDDEN = "forbidden", 403;
    /// 403: the one answer of every refused proof.
    NOT_SHOWN = crate::object::NOT_SHOWN, 403;
    /// 404: no such thing.
    NOT_FOUND = "not-found", 404;
    /// 404: a part is not installed.
    NOT_INSTALLED = "not-installed", 404;
    /// 404: the change is not known.
    UNKNOWN_CHANGE = "unknown-change", 404;
    /// 404: the command is not known.
    UNKNOWN_COMMAND = "unknown-command", 404;
    /// 404: the form is not known.
    UNKNOWN_FORM = "unknown-form", 404;
    /// 404: nobody serves this kind of object.
    UNKNOWN_KIND = "unknown-kind", 404;
    /// 404: the record is not known.
    UNKNOWN_RECORD = "unknown-record", 404;
    /// 404: the scope is not known.
    UNKNOWN_SCOPE = "unknown-scope", 404;
    /// 409: two things serve one kind.
    AMBIGUOUS_KIND = "ambiguous-kind", 409;
    /// 409: a condition that had to hold did not.
    CONDITION_NOT_MET = "condition-not-met", 409;
    /// 409: changed since the caller saw it.
    CONFLICT = "conflict", 409;
    /// 409: a link was not taken.
    LINK_REFUSED = "link-refused", 409;
    /// 409: not decided yet; ask again.
    NOT_YET = "not-yet", 409;
    /// 410: what was asked about is gone for good.
    GONE = "gone", 410;
    /// 413: too large.
    TOO_LARGE = "too-large", 413;
    /// 422: a value is not valid.
    INVALID = "invalid", 422;
    /// 422: the change cannot be taken back.
    NOT_REVERTIBLE = "not-revertible", 422;
    /// 422: the request was understood and is not accepted.
    REJECTED = "rejected", 422;
    /// 422: the step key was used for another request.
    STEP_REUSED = "step-reused", 422;
    /// 429: more proofs than are handed out.
    TOO_MANY_PROOFS = "too-many-proofs", 429;
    /// 500: something that should not happen; says nothing else.
    INTERNAL = "internal", 500;
    /// 501: no way to link the parts.
    NO_LINK_WAY = "no-link-way", 501;
    /// 501: not offered here.
    UNSUPPORTED = "unsupported", 501;
    /// 503: not reachable now.
    UNAVAILABLE = "unavailable", 503;
    /// 503: the module waits for its owner ("me" is not made yet); nothing was done, a read is an empty page with a notice.
    NOT_SET_UP_YET = "not-set-up-yet", 503;
    /// 508: a call came back to itself.
    LOOP = "loop", 508;
}

/// The registry of the kinds above and of the negation of the decision standard.
///
/// # Panics
/// Never for the constants of this file: their words differ (a test holds that).
#[must_use]
pub fn registry() -> Registry<dyn ProblemKind> {
    let mut all: Registry<dyn ProblemKind> = Registry::new();
    for kind in LISTED {
        all.register(Box::new((*kind).clone()))
            .expect("one kind per word");
    }
    all.register(Box::new(ConditionHeld))
        .expect("one kind per word");
    all
}
