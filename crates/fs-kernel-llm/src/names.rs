//! The names of the contract: provider, model, ability and the ids of a turn, a tool call and a proposal.
//!
//! Pattern: Value Objects (checked on creation, never changed). One word: 1 to 128 bytes of ASCII letters, digits and `-_.:/`
//! (model ids of providers look like `name-4-5-2025`, `family:8b`, `org/model`; call ids like `call_abc`). A name that comes from
//! the wire or a catalog is parsed ONCE here. A name is an identifier, never a secret.

use fs_kernel_types::coded::Coded;

use crate::codes::{LlmCode, keys};

/// The longest name, in bytes.
pub const NAME_MAX: usize = 128;

fn word_ok(word: &str) -> bool {
    !word.is_empty()
        && word.len() <= NAME_MAX
        && word
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.' | b':' | b'/'))
}

macro_rules! name {
    ($(#[$doc:meta])* $ty:ident, $what:literal) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $ty(String);

        impl $ty {
            /// A name of this kind.
            ///
            /// # Errors
            /// `name-invalid` when it is not one word of the allowed characters (1 to 128 bytes).
            pub fn new(text: &str) -> Result<Self, Coded<LlmCode>> {
                if word_ok(text) {
                    Ok(Self(text.to_owned()))
                } else {
                    Err(Coded::new(LlmCode::NameInvalid).with_text(keys::WHAT, $what))
                }
            }

            /// The name as text, for the outer edge only (wire, catalog).
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $ty {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

name!(
    /// Pattern: Value Object - the name of a provider as the registry knows it (catalog data, never a constant of the code).
    ProviderName,
    "provider"
);
name!(
    /// Pattern: Value Object - the id of a model as its provider names it (catalog data, never a constant of the code).
    ModelName,
    "model"
);
name!(
    /// Pattern: Value Object - the name of an ability a model has (`tool-use`, `streaming`): catalog data.
    AbilityName,
    "ability"
);
name!(
    /// Pattern: Value Object - the id of one turn; the adapter or the session issues it, and usage is asked by it.
    TurnId,
    "turn"
);
name!(
    /// Pattern: Value Object - the id of one tool call as the provider issued it; the result goes back under the same id.
    CallId,
    "call"
);
name!(
    /// Pattern: Value Object - the id of a proposal the person can take; the host mints it.
    ProposalId,
    "proposal"
);
name!(
    /// Pattern: Value Object - the id a provider gave to one request, for the person's support line; never a secret.
    RequestId,
    "request"
);
name!(
    /// Pattern: Value Object - the name of a tool as a provider's wire format spells it (`^[a-zA-Z0-9_-]{1,128}$` at one provider);
    /// only the one-to-one map `ToolNames` makes it.
    WireToolName,
    "tool"
);
