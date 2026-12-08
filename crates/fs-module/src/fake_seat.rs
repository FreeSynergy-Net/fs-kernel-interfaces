//! The seat of a connection of the fake: a person (the default) or a bot, and the commands only a person may send.
//!
//! Pattern: Fake Object (see `fake`; this file only holds the seat so each file stays small). Deviation: the fake knows
//! exactly two seats and only asks them at `revert`; who may SEND a people-only command is the wrapper's question
//! (`Declaration::admit`), which a `FakeSource` does not have.

use crate::fake::{FakeRefusal, FakeSource, Mode, refuse};
use crate::fake_core::FakeCore;
use crate::fake_core_ids::uuid_number;

impl FakeSource {
    /// The same fake with `command` for people only: a bot connection cannot take back a change it made.
    #[must_use]
    pub fn people_only(self, command: &str) -> Self {
        self.sh.set_people_only(command);
        self
    }

    /// Another connection to the SAME module that is a bot's (same cards and log, own `introduce`).
    #[must_use]
    pub fn bot_connection(&self) -> Self {
        let mut bot = self.connection();
        bot.bot = true;
        bot
    }

    /// The refusal for a bot that asks to take back `change`, if a people-only command made it.
    pub(crate) fn refused_as_bot(&self, change: u128) -> Option<FakeRefusal> {
        let people_only = self
            .sh
            .command_of(change)
            .is_some_and(|command| self.sh.is_people_only(&command));
        let refused =
            self.mode == Mode::BotNeverReverts || (people_only && self.mode != Mode::BotReverts);
        (self.bot && refused).then(|| refuse("forbidden", 403, "human-only"))
    }
}

impl FakeCore {
    /// The same fake whose changes `program` may not read: `command_of` answers it like for a change that never was.
    #[must_use]
    pub fn closed_to(self, program: &str) -> Self {
        self.src
            .sh
            .closed_to
            .borrow_mut()
            .insert(program.to_owned());
        self
    }

    /// Rewrite what the module's change record says about `change` (the `activity` of a `ChangeRef`): `None` = the
    /// record names no command any more, `Some` = it names that command (also one that is not declared). For tests of
    /// "what is unknown is not taken back".
    pub fn set_made_by(&self, change: &str, command: Option<&str>) {
        let Some(id) = uuid_number(change) else {
            return;
        };
        match command {
            Some(command) => self.src.sh.note_command(id, command),
            None => self.src.sh.forget_command(id),
        }
    }
}

impl FakeSource {
    /// The SAME module without the wire (same cards and log): its `command_of` knows the changes made on this
    /// connection's module.
    #[must_use]
    pub fn as_core(&self) -> FakeCore {
        FakeCore::over(self.connection())
    }
}
