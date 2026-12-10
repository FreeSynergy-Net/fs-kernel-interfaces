//! The typed face of the declaration, of the rules question and of their answer beside the older text fields.
//!
//! Pattern: Adapter - as `object::typed_names`: checked names in and out, the text fields stay until contract 0.7.0.

use fs_kernel_decision::ReasonCode;
use fs_types::TypeProblem;
use fs_types::contract_name::{CheckedName, CommandKey, KindName};

use super::{Ask, CommandFacts, Verdict};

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

impl Verdict {
    /// [`Verdict::deny`] with the reason as the ONE code object of the decision standard (cut module-kit KC-1; a fixed
    /// code is `ReasonCode::fixed` in a `const`). No second code type exists.
    #[must_use]
    pub fn deny_code(code: &ReasonCode) -> Self {
        Self::deny(code.as_str())
    }

    /// The code of a no; `Ok(None)` = no reason to give (allowed).
    ///
    /// This is NOT the question "is it allowed": that stays [`Verdict::is_allowed`] alone.
    ///
    /// # Errors
    /// The reason of this no is no [`ReasonCode`] (a rule built it from free text). Still a no.
    pub fn reason_code(&self) -> Result<Option<ReasonCode>, TypeProblem> {
        match self {
            Self::Allow => Ok(None),
            Self::Deny { reason } => ReasonCode::parse(reason).map(Some),
        }
    }
}
