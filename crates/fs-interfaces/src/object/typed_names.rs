//! The typed face of the object model beside its older text fields.
//!
//! Pattern: Adapter - names go in as checked objects and come out as checked objects; the text fields below stay for the
//! callers that have them. Deviation: inherent methods on the existing values instead of a wrapping object, so contract 0.7.0
//! only deletes the text forms. Writing is lossless; reading can fail, because a text field may hold anything.

use fs_types::TypeProblem;
use fs_types::contract_name::{CheckedName, CommandKey, KindName};

use crate::module::Refusal;

use super::{Budget, Command, ConditionSpec, ObjectRef, Permit, Sight, TreeAsk};

impl Command {
    /// [`Command::new`] with checked names (the shape `new` takes in contract 0.7.0).
    #[must_use]
    pub fn named(kind: &KindName, activity: &str, key: &CommandKey) -> Self {
        Self::new(kind.as_str(), activity, key.as_str())
    }

    /// The kind it is for, checked.
    ///
    /// # Errors
    /// [`Command::kind`] is no [`KindName`].
    pub fn kind_name(&self) -> Result<KindName, TypeProblem> {
        KindName::parse(&self.kind)
    }

    /// The key of the command, checked.
    ///
    /// # Errors
    /// The text on the wire is no [`CommandKey`].
    pub fn command_key(&self) -> Result<CommandKey, TypeProblem> {
        CommandKey::parse(&self.what.command)
    }
}

impl ObjectRef {
    /// The object `id` of `kind` (the shape `new` takes in contract 0.7.0).
    #[must_use]
    pub fn named(kind: &KindName, id: &str) -> Self {
        Self::new(kind.as_str(), id)
    }
}

impl TreeAsk {
    /// The same ask, for a root of `kind`.
    #[must_use]
    pub fn of_kind(mut self, kind: &KindName) -> Self {
        kind.as_str().clone_into(&mut self.kind);
        self
    }

    /// The kind of the root, checked.
    ///
    /// # Errors
    /// [`TreeAsk::kind`] is no [`KindName`] (an ask without a kind yet is `Empty`).
    pub fn kind_name(&self) -> Result<KindName, TypeProblem> {
        KindName::parse(&self.kind)
    }
}

impl Sight {
    /// [`Sight::new`] with the kind as a checked name.
    ///
    /// # Errors
    /// What [`Sight::new`] refuses.
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    pub fn named(kind: &KindName, record: &str, word: &str) -> Result<Self, Refusal> {
        Self::new(kind.as_str(), record, word)
    }

    /// The kind of the object, checked.
    ///
    /// # Errors
    /// [`Sight::kind`] is no [`KindName`].
    pub fn kind_name(&self) -> Result<KindName, TypeProblem> {
        KindName::parse(self.kind())
    }
}

impl Permit {
    /// [`Permit::of`] with checked keys (the shape `of` takes in contract 0.7.0). Every rule of `of` holds unchanged.
    ///
    /// # Errors
    /// What [`Permit::of`] refuses: a `profile.` command is a [`CommandKey`] and still never listed.
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    pub fn of_keys(
        commands: impl IntoIterator<Item = CommandKey>,
        conditions: Vec<ConditionSpec>,
        budget: Budget,
    ) -> Result<Self, Refusal> {
        Self::of(
            commands.into_iter().map(|key| key.as_str().to_owned()),
            conditions,
            budget,
        )
    }

    /// [`Permit::lists`] for a checked key.
    #[must_use]
    pub fn lists_key(&self, key: &CommandKey) -> bool {
        self.lists(key.as_str())
    }
}
