//! Pattern: Command (made from data) - a form line turns a signal into a command.
//!
//! Which signal becomes which command: data of a form description, not code.

use fs_interfaces::module::{Refusal, Value};
use fs_interfaces::object::{AtEdge, CheckedName, Command, CommandKey, KindName};

use crate::Signal;
use crate::vocabulary::field;

/// Pattern: Command (made from data) - one line of a form: "when `signal` happens to an object of kind `of`, send `command`".
/// The host applies the lines of the open form to every signal and sends the commands through its `Dispatch`; the module decides.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OnSignal {
    /// The signal key this line listens to.
    pub signal: String,
    /// The kind of object it is for; the command is routed by it.
    pub of: String,
    /// The AS2 activity of the command (`Move`, `Update` ...).
    pub activity: String,
    /// The command key (`piece.select`).
    pub command: String,
}

impl OnSignal {
    /// The command for `signal`, or `None` if this line is not about it. The record is the object the signal happened to; the
    /// signal's details and the second object travel as arguments.
    #[must_use]
    pub fn command_for(&self, signal: &Signal) -> Option<Command> {
        if signal.key != self.signal || signal.of != self.of {
            return None;
        }
        let mut command = Command::new(&self.of, &self.activity, &self.command);
        command.what.record = Some(signal.node.clone());
        command.what.args.clone_from(&signal.values);
        if !signal.other.is_empty() {
            command
                .what
                .args
                .push(Value::new(field::OTHER, &signal.other));
        }
        Some(command)
    }

    /// A line with checked names (the field types of contract 0.7.0).
    #[must_use]
    pub fn named(signal: &str, of: &KindName, activity: &str, command: &CommandKey) -> Self {
        Self {
            signal: signal.into(),
            of: of.as_str().into(),
            activity: activity.into(),
            command: command.as_str().into(),
        }
    }

    /// [`OnSignal::of`], checked. Whoever reads a form description asks it there, so a bad line is refused when it is
    /// read and not silent forever after.
    ///
    /// # Errors
    /// `bad-arguments` 400: no [`KindName`].
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    pub fn of_name(&self) -> Result<KindName, Refusal> {
        KindName::at_edge(&self.of)
    }

    /// [`OnSignal::command`], checked, like [`OnSignal::of_name`].
    ///
    /// # Errors
    /// `bad-arguments` 400: no [`CommandKey`].
    #[allow(clippy::result_large_err)]
    pub fn command_key(&self) -> Result<CommandKey, Refusal> {
        CommandKey::at_edge(&self.command)
    }
}
