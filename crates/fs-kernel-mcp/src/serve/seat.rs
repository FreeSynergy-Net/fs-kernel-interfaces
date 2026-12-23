//! The seat of the connection the tools run on: a bot or AI seat, never a person's own.
//!
//! Pattern: Guard (a proof object) - a [`BotSeat`] can only be made from the [`Context`] of a connection that is NOT a person in
//! person, and [`super::TasksCalls`] can only be made with one, so the composition of a program cannot start the tools on a person's own
//! seat by forgetting a check. The check is made once, at startup, by the one place that knows the connection.
//!
//! Why: the program's door decides each write by who is on the connection. The tools run for an AI; on a person's own connection
//! they would write AS that person (`Context::in_person`), where the door lets everything through that the person may do.
//! On a bot or AI seat the door applies the permit of the run, and a bot without one is read only.

use std::fmt;

use fs_kernel_interfaces::module::Context;

/// Proof that the connection of the tools is a bot or AI seat (or a run on a person's seat), not a person in person.
#[derive(Clone, Copy, Debug)]
pub struct BotSeat(());

/// The refusal: the connection is a person's own seat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PersonSeat;

impl fmt::Display for PersonSeat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "the tools must not run on the seat of a person in person: give them a bot or AI seat",
        )
    }
}

impl std::error::Error for PersonSeat {}

impl BotSeat {
    /// The seat of the connection `connection`, if it is not a person in person.
    ///
    /// # Errors
    /// [`PersonSeat`] if a person acts here themselves ([`Context::in_person`]).
    pub fn of(connection: &Context) -> Result<Self, PersonSeat> {
        if connection.in_person() {
            Err(PersonSeat)
        } else {
            Ok(Self(()))
        }
    }
}
