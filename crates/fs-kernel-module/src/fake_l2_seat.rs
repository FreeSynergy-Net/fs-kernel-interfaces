//! Which command made a change, and which commands only a person may send: what the fake needs for the rule "the undo
//! of a people-only command is for people only".
//!
//! Pattern: Fake Object (see `fake_l2`; this file only holds the record "change -> command" so each file stays small).

use crate::fake_core_ids::uuid_number;
use crate::fake_l2::{Outcome, Shared};

impl Shared {
    /// Remember that `command` made the change `change`.
    pub(crate) fn note_command(&self, change: u128, command: &str) {
        self.made_by.borrow_mut().insert(change, command.to_owned());
    }

    /// The record no longer names a command for `change`.
    pub(crate) fn forget_command(&self, change: u128) {
        self.made_by.borrow_mut().remove(&change);
    }

    /// The same for the outcome of a write: only a change that happened has a command.
    pub(crate) fn note_done(&self, out: &Outcome, command: &str) {
        if let Outcome::Done(entry) = out {
            self.note_command(entry.id, command);
        }
    }

    /// The command that made `change` (for an undo: the command of the change it took back).
    pub(crate) fn command_of(&self, change: u128) -> Option<String> {
        self.made_by.borrow().get(&change).cloned()
    }

    /// From now on only a person may send `command`.
    pub(crate) fn set_people_only(&self, command: &str) {
        self.people_only.borrow_mut().insert(command.to_owned());
    }

    /// Whether only a person may send `command`.
    pub(crate) fn is_people_only(&self, command: &str) -> bool {
        self.people_only.borrow().contains(command)
    }

    /// What `ModuleCore::command_of` answers to `program`: `None` for a text that is no id, an unknown change, a change
    /// without a record, and for a program the fake is closed to.
    pub(crate) fn command_for(&self, program: &str, change: &str) -> Option<String> {
        if self.closed_to.borrow().contains(program) {
            return None;
        }
        self.command_of(uuid_number(change)?)
    }
}
