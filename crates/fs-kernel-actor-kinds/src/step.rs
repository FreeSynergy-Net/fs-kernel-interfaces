//! What is about to happen to an actor.
//!
//! Pattern: Parameter Object - what a rule is asked about, beside the facts as they are now.

use fs_kernel_types::contract_name::{CheckedName, CommandKey};

use crate::{ActorKindKey, MemberCount, StateKey};

/// Pattern: Parameter Object - one step the home module is about to take: the command and what it would change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    command: CommandKey,
    state: Option<StateKey>,
    kind: Option<ActorKindKey>,
    members_after: Option<MemberCount>,
}

impl Step {
    /// The step of `command`.
    #[must_use]
    pub fn of(command: CommandKey) -> Self {
        Self {
            command,
            state: None,
            kind: None,
            members_after: None,
        }
    }

    /// The step of the rules asked before an actor stops being a `kind` (`actor.kind.leave`).
    ///
    /// # Panics
    /// Never: the command is a fixed text of the right form.
    #[must_use]
    pub fn leaving(kind: ActorKindKey) -> Self {
        Self::of(fixed("actor.kind.leave")).about_kind(kind)
    }

    /// The step of the rules asked before an actor becomes a `kind` (`actor.kind.enter`).
    ///
    /// # Panics
    /// Never: the command is a fixed text of the right form.
    #[must_use]
    pub fn entering(kind: ActorKindKey) -> Self {
        Self::of(fixed("actor.kind.enter")).about_kind(kind)
    }

    /// The state that is entered or left.
    #[must_use]
    pub fn about_state(mut self, state: StateKey) -> Self {
        self.state = Some(state);
        self
    }

    /// The kind that is entered or left.
    #[must_use]
    pub fn about_kind(mut self, kind: ActorKindKey) -> Self {
        self.kind = Some(kind);
        self
    }

    /// How many members there are once the step is done.
    #[must_use]
    pub fn with_members_after(mut self, count: MemberCount) -> Self {
        self.members_after = Some(count);
        self
    }

    /// The command.
    #[must_use]
    pub fn command(&self) -> &CommandKey {
        &self.command
    }

    /// The state the step is about, if it is about one.
    #[must_use]
    pub fn state(&self) -> Option<&StateKey> {
        self.state.as_ref()
    }

    /// The kind the step is about, if it is about one.
    #[must_use]
    pub fn kind(&self) -> Option<&ActorKindKey> {
        self.kind.as_ref()
    }

    /// The members after the step, if it changes them.
    #[must_use]
    pub fn members_after(&self) -> Option<MemberCount> {
        self.members_after
    }
}

/// A command key this contract names itself.
fn fixed(command: &'static str) -> CommandKey {
    CommandKey::parse(command).expect("a fixed command key")
}
