//! The seat of a connection of the fake: a person (the default) or a bot, and the commands only a person may send.
//!
//! Pattern: Fake Object (see `fake`; this file only holds the seat so each file stays small). Deviation: the fake knows
//! exactly two seats and only asks the bot's at `revert`, where the wire plays the wrapper (`Guarded`) and asks
//! `admit_revert` over the same module; who may SEND a people-only command is not asked here. The context of the bot
//! comes from the test: a fake makes none.

use fs_kernel_interfaces::module::{Context, admit_revert};
use fs_kernel_interfaces::object::Keyed;

use crate::fake::{FakeRefusal, FakeSource, Mode, refuse};
use crate::fake_core::FakeCore;
use crate::fake_core_ids::{uuid_number, uuid_text};

impl FakeSource {
    /// The same fake with `command` for people only: a bot connection cannot take back a change it made.
    #[must_use]
    pub fn people_only(self, command: &str) -> Self {
        self.sh.set_people_only(command);
        self
    }

    /// Another connection to the SAME module that is a bot's (same cards and log, own `introduce`); `seat` is what
    /// the module is told about it at `revert` (its actor is the bot).
    #[must_use]
    pub fn bot_connection(&self, seat: Context) -> Self {
        let mut bot = self.connection();
        bot.bot = Some(Box::new(seat));
        bot
    }

    /// The refusal for a bot that asks to take back `change`, as the wrapper would give it: `admit_revert` over the
    /// same module. Two modes break the rule on purpose.
    pub(crate) async fn refused_revert(&self, change: u128) -> Option<FakeRefusal> {
        let seat = self.bot.as_ref()?;
        match self.mode {
            Mode::BotReverts => None,
            Mode::BotNeverReverts => Some(refuse("forbidden", 403, "human-only")),
            _ => admit_revert(&self.as_core(), seat, &uuid_text(change))
                .await
                .err()
                .map(|no| refuse(no.kind().key(), no.status().code(), no.detail())),
        }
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
