//! The typed face of the declaration and of the rules question beside their older text fields.
//!
//! Pattern: Adapter - as `object::typed_names`: checked names in and out, the text fields stay until contract 0.7.0.

use fs_types::TypeProblem;
use fs_types::contract_name::{CheckedName, CommandKey, KindName};

use super::{Ask, CommandFacts};

impl CommandFacts {
    /// [`CommandFacts::new`] with checked names (the shape `new` takes in contract 0.7.0).
    #[must_use]
    pub fn named(key: &CommandKey, kind: &KindName, activity: &str) -> Self {
        Self::new(key.as_str(), kind.as_str(), activity)
    }

    /// The contract key, checked.
    ///
    /// # Errors
    /// [`CommandFacts::key`] is no [`CommandKey`].
    pub fn command_key(&self) -> Result<CommandKey, TypeProblem> {
        CommandKey::parse(&self.key)
    }

    /// The kind of object it is for, checked.
    ///
    /// # Errors
    /// [`CommandFacts::kind`] is no [`KindName`].
    pub fn kind_name(&self) -> Result<KindName, TypeProblem> {
        KindName::parse(&self.kind)
    }
}

impl Ask<'_> {
    /// The key that is asked about, checked. Rules that compare keys compare these objects, never the text.
    ///
    /// # Errors
    /// [`Ask::command`] is no [`CommandKey`]; rules treat that as a command they do not know (refuse).
    pub fn command_key(&self) -> Result<CommandKey, TypeProblem> {
        CommandKey::parse(self.command)
    }
}
