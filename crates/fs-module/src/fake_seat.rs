//! The seat of a connection of the fake: a person (the default) or a bot, and the commands only a person may send.
//!
//! Pattern: Fake Object (see `fake`; this file only holds the seat so each file stays small). Deviation: the fake knows
//! exactly two seats and only asks them at `revert`; who may SEND a people-only command is the wrapper's question
//! (`Declaration::admit`), which a `FakeSource` does not have.

use crate::fake::{FakeSource, Mode, Refusal, refuse};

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
    pub(crate) fn refused_as_bot(&self, change: u128) -> Option<Refusal> {
        let people_only = self
            .sh
            .command_of(change)
            .is_some_and(|command| self.sh.is_people_only(&command));
        (self.bot && people_only && self.mode != Mode::BotReverts)
            .then(|| refuse("forbidden", 403, "human-only"))
    }
}
