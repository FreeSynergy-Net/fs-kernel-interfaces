//! What the rows of "the undo of a people-only command" need.
//!
//! Pattern: Parameter Object - the data of one setup with two seats.

use fs_interfaces::formsource_capnp::form_source;

use crate::Sample;

/// A change a person made with a command declared `human_only`, one with a command that is not, and a seat that is not
/// that person. Build it with [`PeopleOnlyCase::new`].
#[derive(Clone)]
#[non_exhaustive]
pub struct PeopleOnlyCase {
    /// A valid call of a command declared `human_only` that changes ONE record; it is sent on
    /// [`crate::FormSourceFixture::client`], which must be a person at their own connection.
    pub sample: Sample,
    /// The positive control: a valid call of a command NOT declared `human_only` that changes ONE record, also sent by
    /// the person. `other` MUST be able to take that change back (row HR0); else its refusal in HR1 proves nothing.
    pub open: Sample,
    /// A connection to the SAME module whose seat is NOT a person at their own connection (a bot, or a run a person
    /// started) and that the module's rules otherwise ALLOW to take changes back - so a refusal can only come from the
    /// command being for people only.
    pub other: form_source::Client,
}

impl PeopleOnlyCase {
    /// The case of `sample`, with `open` as the control and `other` as the seat that must be refused.
    #[must_use]
    pub fn new(sample: Sample, open: Sample, other: form_source::Client) -> Self {
        Self {
            sample,
            open,
            other,
        }
    }
}
