//! A command: an AS2 activity in the envelope, and the same command with its proven sender.
//!
//! Pattern: Command - a function is a value. Modules speak with each other AND with themselves through it (one path).
//! AS2 reading: `type` = [`Command::activity`], `object` = the record, `actor` = the sender, `instrument` = the program (`Claimed`),
//! `context` = the run (`StepRef`). Deviation: the sender is NOT a field the caller fills. A [`Command`] has no sender; the receiving
//! end of the link stamps it from the connection ([`Stamped`]). "Carries who sent it" is true from there on, and never forgeable.

use fs_types::Utc;

use crate::module::{Context, Invocation, Value};

use super::Trail;

/// Pattern: Command - what is asked, of which kind of object, as which AS2 activity, under which workflows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Command {
    /// The kind of object it is for: the name of its `fs_types::TypeDescription` (`Person`). The link routes by it.
    pub kind: String,
    /// The AS2 activity type (`Create`, `Update`, `Delete`, `Add`, `Move` ...), from the declaration of the command.
    pub activity: String,
    /// Command key, record, arguments, expectation and step: the existing wire form (`FormSource.invokeIf`).
    pub what: Invocation,
    /// The workflows above this command (guard against endless self-calls).
    pub trail: Trail,
}

impl Command {
    /// The command `key` (`person.update`) for an object of `kind`, as AS2 `activity`. No record, no arguments yet.
    #[must_use]
    pub fn new(kind: &str, activity: &str, key: &str) -> Self {
        Self {
            kind: kind.into(),
            activity: activity.into(),
            what: Invocation {
                command: key.into(),
                ..Invocation::default()
            },
            trail: Trail::default(),
        }
    }

    /// On the record `id`.
    #[must_use]
    pub fn on(mut self, id: &str) -> Self {
        self.what.record = Some(id.into());
        self
    }

    /// With the argument `path` = `text` (field name of the module).
    #[must_use]
    pub fn arg(mut self, path: &str, text: &str) -> Self {
        self.what.args.push(Value::new(path, text));
        self
    }

    /// Under the workflows of `trail`.
    #[must_use]
    pub fn under(mut self, trail: Trail) -> Self {
        self.trail = trail;
        self
    }

    /// The command with its sender. ONLY the receiving end of a link calls this, with the context of the connection.
    /// Honest limit: Rust cannot restrict a `pub` function to one other crate, so a gate checks the call sites (only the crates
    /// that hold a connection, e.g. `fs-rpc`; tests excepted). The name says what the caller claims by calling it.
    #[must_use]
    pub fn stamped_by_connection(self, who: Context, at: Utc) -> Stamped {
        Stamped {
            who,
            at,
            command: self,
        }
    }
}

/// Pattern: Command (received) - the complete AS2 activity: what, by whom, when. Handlers get only this.
/// `who` is from the connection (see [`Context`]); the rules were asked BEFORE a handler sees it.
/// Read only: the fields are private, so a stamp is never changed after it was made (a holder of a `Stamped`, or of a clone,
/// cannot write another sender into it).
#[derive(Clone, Debug)]
pub struct Stamped {
    who: Context,
    at: Utc,
    command: Command,
}

impl Stamped {
    /// The proven sender.
    #[must_use]
    pub fn who(&self) -> &Context {
        &self.who
    }

    /// The time the command counts for ("now" of the module, or the event's own time at an import).
    #[must_use]
    pub fn at(&self) -> Utc {
        self.at
    }

    /// What was asked.
    #[must_use]
    pub fn command(&self) -> &Command {
        &self.command
    }
}
