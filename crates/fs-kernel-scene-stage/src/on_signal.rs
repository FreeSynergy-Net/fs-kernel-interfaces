//! Pattern: Command (made from data) - a form line turns a signal into a command.
//!
//! Which signal becomes which command: data of a form description, not code.

use fs_kernel_interfaces::module::Value;
use fs_kernel_interfaces::object::{CheckedName, Command, CommandKey, KindName};

use crate::Signal;
use crate::vocabulary::field;

/// Pattern: Command (made from data) - one line of a form: "when `signal` happens to an object of kind `of`, send `command`".
/// The host applies the lines of the open form to every signal and sends the commands through its `Dispatch`; the module decides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnSignal {
    /// The signal key this line listens to.
    pub signal: String,
    /// The kind of object it is for; the command is routed by it. Whoever reads the form description parses it there and
    /// refuses a bad word with the line named: a line never lives with a kind that names no object.
    pub of: KindName,
    /// The AS2 activity of the command (`Move`, `Update` ...).
    pub activity: String,
    /// The command key (`piece.select`), parsed where the form description is read, like `of`.
    pub command: CommandKey,
}

impl OnSignal {
    /// The command for `signal`, or `None` if this line is not about it. The record is the object the signal happened to; the
    /// signal's details and the second object travel as arguments.
    #[must_use]
    pub fn command_for(&self, signal: &Signal) -> Option<Command> {
        if signal.key != self.signal || signal.of != self.of.as_str() {
            return None;
        }
        let mut command = Command::new(self.of.clone(), &self.activity, &self.command);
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
