//! Pattern: Command (made from data) - a form line turns a signal into a command.
//!
//! Which signal becomes which command: data of a form description, not code.

use fs_interfaces::module::Value;
use fs_interfaces::object::{CheckedName, Command, KindName};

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
        // `of` is stored data: this is its edge. A word that is no kind name names no object, so the line is not about it.
        let kind = KindName::parse(&self.of).ok()?;
        let mut command = Command::new(kind, &self.activity, &self.command);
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
}
