//! A command: an AS2 activity in the envelope, and the same command with its proven sender.
//!
//! Pattern: Command - a function is a value. Modules speak with each other AND with themselves through it (one path).
//! AS2 reading: `type` = [`Command::activity`], `object` = the record, `actor` = the sender, `instrument` = the program (`Claimed`),
//! `context` = the run (`StepRef`). Deviation: the sender is NOT a field the caller fills. A [`Command`] has no sender; the receiving
//! end of the link stamps it from the connection ([`Stamped`]). "Carries who sent it" is true from there on, and never forgeable.

use crate::module::kinds;
use fs_kernel_types::Utc;

use crate::module::{Context, Invocation, ProgramName, Refusal, Value};

use super::{
    CheckedName, CommandKey, KindName, PROOFS_MAX, ProfileRef, Proof, Proven, Trail, not_shown,
};

/// Pattern: Command - what is asked, of which kind of object, as which AS2 activity, under which workflows.
/// No `==`: it carries proofs, and a proof is never compared.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Command {
    /// The kind of object it is for: the name of its `fs_kernel_types::TypeDescription` (`Person`). The link routes by it.
    pub kind: KindName,
    /// The AS2 activity type (`Create`, `Update`, `Delete`, `Add`, `Move` ...), from the declaration of the command.
    pub activity: String,
    /// Command key, record, arguments, expectation and step: the existing wire form (`FormSource.invokeIf`).
    pub what: Invocation,
    /// The workflows above this command (guard against endless self-calls).
    pub trail: Trail,
    /// Proofs of sight for objects of OTHER modules this command names (`object::proof`), each with the parameter it
    /// is for. Attached by the caller's router from the declaration of the command, redeemed by the receiving module;
    /// never a right by themselves, and never written down ([`Command::without_proofs`]).
    pub proofs: Vec<Proven>,
}

impl Command {
    /// The command `key` (`person.update`) for an object of `kind`, as AS2 `activity`. No record, no arguments yet.
    #[must_use]
    pub fn new(kind: KindName, activity: &str, key: &CommandKey) -> Self {
        Self {
            kind,
            activity: activity.into(),
            what: Invocation {
                command: key.as_str().into(),
                ..Invocation::default()
            },
            trail: Trail::default(),
            proofs: Vec::new(),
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

    /// With a proof of sight for the object of another module that the parameter `param` names.
    #[must_use]
    pub fn proving(mut self, param: &str, proof: Proof) -> Self {
        self.proofs.push(Proven::new(param, proof));
        self
    }

    /// The ONE proof that came for the parameter `param`. The receiving module asks this for a parameter that declares
    /// `sees`, and redeems exactly what it gets, once.
    ///
    /// # Errors
    /// `bad-arguments` 400, before any redeem: the command carries more than [`PROOFS_MAX`] proofs, or two for this
    /// parameter. `not-shown` 403: none came for it.
    #[allow(clippy::result_large_err)]
    pub fn proof_for(&self, param: &str) -> Result<&Proof, Refusal> {
        if self.proofs.len() > PROOFS_MAX {
            return Err(Refusal::saying(&kinds::BAD_ARGUMENTS, "too many proofs"));
        }
        let mut named = self.proofs.iter().filter(|p| p.param() == param);
        let first = named.next().ok_or_else(not_shown)?;
        if named.next().is_some() {
            return Err(Refusal::saying(
                &kinds::BAD_ARGUMENTS,
                "two proofs for one parameter",
            ));
        }
        Ok(first.proof())
    }

    /// The same command without its proofs: what is stored, logged, traced or replayed. A proof is never written down.
    #[must_use]
    pub fn without_proofs(mut self) -> Self {
        self.proofs.clear();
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

    /// The command of a RUN (a workflow run, a capture run, an AI or a machine doing a task), with its sender and the profile
    /// of the run. ONLY the receiving end of a link calls this, like [`Command::stamped_by_connection`] and under the same gate:
    /// the profile is what the connection was started with, never what the caller or the trail says.
    #[must_use]
    pub fn stamped_by_run(self, who: Context, at: Utc, profile: ProfileRef) -> Stamped {
        self.stamped_by_connection(who.in_run(profile), at)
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

    /// The profile of the run this command belongs to, read from the connection ([`Context::run`]: ONE place); `None` = no run (a person working in their own program).
    /// A bot without a profile is NOT free: the receiving end gives it the empty permit.
    #[must_use]
    pub fn profile(&self) -> Option<&ProfileRef> {
        self.who.run()
    }

    /// The calling program, read from the connection ([`Context::program`]: ONE place); `None` = no program is known, and
    /// whoever decides by the program treats that as read only.
    #[must_use]
    pub fn program(&self) -> Option<&ProgramName> {
        self.who.program()
    }

    /// What was asked.
    #[must_use]
    pub fn command(&self) -> &Command {
        &self.command
    }

    /// Pattern: Prototype - the same stamp on a copy with ONLY the arguments replaced (additive; the receiving end uses it
    /// when it must narrow or complete the arguments, e.g. after a check).
    /// `who` and `at` are kept by construction: the caller cannot pass them, so a sender is never changed. Kind, activity,
    /// command key, record, expectation, step and trail stay as they were; `self` is not changed.
    /// All proofs are DROPPED: a proof of sight belongs to the object a parameter named, and new arguments may name another
    /// one, so a re-argued command asks for its proofs anew (the original keeps its own).
    #[must_use]
    pub fn with_args(&self, args: Vec<Value>) -> Stamped {
        let mut command = self.command.clone();
        command.what.args = args;
        command.proofs.clear();
        Stamped {
            who: self.who.clone(),
            at: self.at,
            command,
        }
    }
}
