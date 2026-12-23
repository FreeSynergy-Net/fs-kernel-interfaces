//! The codes of the language-model contract: what was named wrong, and why a tool call was refused. Never a sentence.
//!
//! Pattern: none, enums with total `match`es (as `NotificationCode`). A code is never renamed or reused once released; a new one is
//! appended to the enum AND to `ALL`. Message keys: `llm-error-<name>` and `llm-refusal-<name>`.

use fs_kernel_types::coded::ErrorCode;

/// What the contract found wrong in a value, without a sentence.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LlmCode {
    /// A name (provider, model, ability, id) does not have the form: 1 to 128 bytes, ASCII letters, digits, `-`, `_`, `.`, `:`, `/`.
    NameInvalid,
    /// A money amount is no money, or a price and a cap do not count in the same currency.
    MoneyInvalid,
    /// Two command keys map to one provider tool name, or a key has no valid provider name.
    ToolNameCollision,
}

impl ErrorCode for LlmCode {
    const PREFIX: &'static str = "llm-error-";
    const ALL: &'static [Self] = &[
        Self::NameInvalid,
        Self::MoneyInvalid,
        Self::ToolNameCollision,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::NameInvalid => "name-invalid",
            Self::MoneyInvalid => "money-invalid",
            Self::ToolNameCollision => "tool-name-collision",
        }
    }
}

/// Why a tool call was refused: the reason code that goes back to the model (and into the audit line).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToolRefusal {
    /// The command key is not declared.
    UnknownCommand,
    /// The model sent an argument the command does not have.
    UnknownParam,
    /// A required argument is missing.
    MissingParam,
    /// An argument was sent more than once and takes one value.
    TooManyValues,
    /// An argument value does not fit its type (or carries a text map).
    BadValue,
    /// The word is not listed in the permit profile of the run.
    NotInProfile,
    /// The AI actor of the run has no right to the word.
    ActorNotAllowed,
    /// The word is closed to an AI (not for AI, or only for the seat of a module).
    NotForAi,
    /// The person's Allow does not cover the word.
    PersonDenied,
    /// The result is of a kind that must not leave this machine and the provider is remote.
    NotForRemote,
}

impl ErrorCode for ToolRefusal {
    const PREFIX: &'static str = "llm-refusal-";
    const ALL: &'static [Self] = &[
        Self::UnknownCommand,
        Self::UnknownParam,
        Self::MissingParam,
        Self::TooManyValues,
        Self::BadValue,
        Self::NotInProfile,
        Self::ActorNotAllowed,
        Self::NotForAi,
        Self::PersonDenied,
        Self::NotForRemote,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::UnknownCommand => "unknown-command",
            Self::UnknownParam => "unknown-param",
            Self::MissingParam => "missing-param",
            Self::TooManyValues => "too-many-values",
            Self::BadValue => "bad-value",
            Self::NotInProfile => "not-in-profile",
            Self::ActorNotAllowed => "actor-not-allowed",
            Self::NotForAi => "not-for-ai",
            Self::PersonDenied => "person-denied",
            Self::NotForRemote => "not-for-remote",
        }
    }
}

/// The parameter keys of the codes.
pub mod keys {
    /// What kind of name was bad.
    pub const WHAT: &str = "what";
    /// The bad value itself.
    pub const VALUE: &str = "value";
}
