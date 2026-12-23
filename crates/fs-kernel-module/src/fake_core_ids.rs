//! The ids and the `ChangeRef` of a log entry of the fake (`FakeCore` and the change feed of the level 2 fake).
//!
//! Pattern: Adapter (a log `Entry` of the fake as the value `ChangeRef` of the module contract; the id as UUID text).

use fs_kernel_interfaces::module::{ChangeKind, ChangeRef};
use fs_kernel_types::Utc;
use fs_kernel_types::{BasicValue as _, ChangeOrigin, Reference};

use crate::fake_l2::Entry;
use crate::fake_l2_wire::PERSON;

/// The text of a UUID (8-4-4-4-12, lower case): the form a change id has as text.
pub(crate) fn uuid_text(id: u128) -> String {
    let h = format!("{id:032x}");
    format!(
        "{}-{}-{}-{}-{}",
        &h[..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..]
    )
}

/// The number behind a UUID text; `None` if it is none.
pub(crate) fn uuid_number(text: &str) -> Option<u128> {
    let h: String = text.chars().filter(|c| *c != '-').collect();
    (h.len() == 32)
        .then(|| u128::from_str_radix(&h, 16).ok())
        .flatten()
}

/// A log entry as a `ChangeRef` (the person is the one the fake says for every connection).
pub(crate) fn change_ref(e: &Entry) -> ChangeRef {
    let c = ChangeRef::new(
        &uuid_text(e.id),
        &e.object,
        &e.rev.to_string(),
        &e.before_rev.map(|r| r.to_string()).unwrap_or_default(),
        ChangeOrigin::new(
            Some(Reference::parse(PERSON).expect("the fake person is a reference")),
            &e.who.program,
            &e.who.instance,
            &e.who.device,
        )
        .expect("the fake program, instance and device are clean lines"),
        ChangeKind::of_as2(e.kind),
        Utc::from_millis(e.at),
    );
    if e.undoes == 0 {
        c
    } else {
        c.undoing(&uuid_text(e.undoes))
    }
}
