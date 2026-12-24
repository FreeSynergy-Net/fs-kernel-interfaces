//! The brake as ONE decision.
//!
//! Pattern: Specification (asynchronous kind): the gate is a `DecideAsync` rule over the facts of one call.

use fs_kernel_decision::{DecideAsync, NeedKey, Needed, Pending};

use crate::{Allowance, CallAsk, Refused};

/// What a "ask the person" waits for: the person's answer, kept as module state under the call id.
pub const PERSON_ANSWER: NeedKey = NeedKey::fixed("person.answer");

/// The not-yet of a call that must be asked: it waits for [`PERSON_ANSWER`]. THE one way to say "ask"; the question itself is
/// the stored tool call of the message module, found by [`CallAsk::call`].
#[must_use]
pub fn person_answer() -> Pending {
    Pending::missing(Needed::of(PERSON_ANSWER))
}

/// Pattern: Specification - the gate every AI call passes: a `DecideAsync` over a [`CallAsk`] with the answers
/// `Yes(Allowance)`, `No(Refused)` and `NotYet(`[`person_answer`]`)` (ask). Fail shut: a gate that cannot read its state
/// answers no or not-yet, never yes; it never answers `Nothing` (the kit fails it; a door treats `Nothing` as no).
///
/// The door enforces the answer, once (rights and security checks stay in the door); a gate never excuses a call. Any
/// object that implements the `DecideAsync` is a gate.
pub trait Gate: DecideAsync<CallAsk, Yes = Allowance, No = Refused> {}

impl<T> Gate for T where T: DecideAsync<CallAsk, Yes = Allowance, No = Refused> + ?Sized {}
