//! What the fake did, as the values of the module contract (`Applied`, `Refusal`, the typed conflict).
//!
//! Pattern: Adapter (one way) - from the fake's own outcome (`Outcome`, `fake::FakeRefusal`) to the contract values; no logic of its own.

#![allow(clippy::result_large_err)] // `module::Refusal` is the error type of the contract

use fs_interfaces::module::{Applied, Conflict, FieldClash};

use crate::fake::FakeRefusal;
use crate::fake_core_ids::change_ref;
use crate::fake_l2::{Entry, Outcome};

/// The refusal of the fake as the value of the module contract (`form-source-` is the problem type, the module says the bare kind).
#[allow(deprecated)] // The fake hands on what it is told, a broken refusal too (kit modes); the checked ways would mend it.
pub(crate) fn refusal(why: &FakeRefusal) -> fs_interfaces::module::Refusal {
    let mut r = fs_interfaces::module::Refusal::default();
    why.kind
        .strip_prefix("form-source-")
        .unwrap_or(&why.kind)
        .clone_into(&mut r.kind);
    r.status = why.status;
    r.detail.clone_from(&why.detail);
    r
}

fn applied(e: &Entry) -> Applied {
    let mut a = Applied::default();
    if e.after.is_some() {
        a.record.clone_from(&e.object);
    }
    e.text.clone_into(&mut a.text);
    a.change = Some(change_ref(e));
    a
}

#[allow(deprecated)] // As `refusal`.
pub(crate) fn outcome(out: Outcome) -> Result<Applied, fs_interfaces::module::Refusal> {
    match out {
        Outcome::Done(e) => Ok(applied(&e)),
        Outcome::Refused(why) => Err(refusal(&why)),
        Outcome::Clash { by, fields } => {
            let mut r = refusal(&crate::fake::refuse("conflict", 409, "changed since"));
            r.kind = "conflict".into();
            if let Some(by) = by {
                let fields = fields
                    .iter()
                    .map(|(p, c, m)| FieldClash::new(p, c, m).on(&by.object))
                    .collect();
                r = fs_interfaces::module::Refusal::conflict(
                    &r.detail,
                    Conflict::new(change_ref(&by), fields),
                );
            }
            Err(r)
        }
    }
}
