//! The typed face of what a module declares beside its older text fields.
//!
//! Pattern: Adapter - as `fs_interfaces::object::typed_names`: checked names in and out, the text fields stay until
//! contract 0.7.0.

use fs_interfaces::module::{Audience, HasAudience};
use fs_types::TypeProblem;
use fs_types::contract_name::{CheckedName, CommandKey, KindKey, KindName};

use crate::{CommandKind, DeclaredCommand, DeclaredKind, UnsaidField};

impl DeclaredCommand {
    /// [`DeclaredCommand::new`] with a checked key (the shape `new` takes in contract 0.7.0).
    #[must_use]
    pub fn keyed(key: &CommandKey, kind: CommandKind) -> Self {
        Self::new(key.as_str(), kind)
    }

    /// The contract key, checked.
    ///
    /// # Errors
    /// [`DeclaredCommand::key`] is no [`CommandKey`].
    pub fn command_key(&self) -> Result<CommandKey, TypeProblem> {
        CommandKey::parse(&self.key)
    }

    /// The key of the command that takes this one back, checked; `Ok(None)` = it cannot be taken back.
    ///
    /// # Errors
    /// [`DeclaredCommand::revert`] is there and is no [`CommandKey`]. Never read as "cannot be taken back".
    pub fn revert_key(&self) -> Result<Option<CommandKey>, TypeProblem> {
        self.revert.as_deref().map(CommandKey::parse).transpose()
    }

    /// The kind of object it is for, checked; `Ok(None)` = not declared.
    ///
    /// # Errors
    /// [`DeclaredCommand::object`] is there and is no [`KindName`].
    pub fn object_name(&self) -> Result<Option<KindName>, TypeProblem> {
        self.object.as_deref().map(KindName::parse).transpose()
    }
}

impl DeclaredKind {
    /// [`DeclaredKind::new`] with a checked key (the shape `new` takes in contract 0.7.0).
    #[must_use]
    pub fn keyed(kind: &KindKey) -> Self {
        Self::new(kind.as_str())
    }

    /// [`DeclaredKind::for_object`] with a checked name.
    #[must_use]
    pub fn of_object(self, object: &KindName) -> Self {
        self.for_object(object.as_str())
    }

    /// The key of this kind, checked.
    ///
    /// # Errors
    /// [`DeclaredKind::kind`] is no [`KindKey`].
    pub fn kind_key(&self) -> Result<KindKey, TypeProblem> {
        KindKey::parse(&self.kind)
    }

    /// The name of the type description of its records, checked; `Ok(None)` = not declared.
    ///
    /// # Errors
    /// [`DeclaredKind::object`] is there and is no [`KindName`].
    pub fn object_name(&self) -> Result<Option<KindName>, TypeProblem> {
        self.object.as_deref().map(KindName::parse).transpose()
    }
}

impl UnsaidField {
    /// The command key, checked.
    ///
    /// # Errors
    /// [`UnsaidField::command`] is no [`CommandKey`].
    pub fn command_key(&self) -> Result<CommandKey, TypeProblem> {
        CommandKey::parse(&self.command)
    }
}

impl HasAudience for DeclaredCommand {
    fn audience(&self) -> Audience {
        Audience::from_human_only(self.human_only)
    }
}
