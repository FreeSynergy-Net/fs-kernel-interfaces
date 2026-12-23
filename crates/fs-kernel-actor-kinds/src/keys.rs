//! The keys of this contract.
//!
//! Pattern: Value Object under a Layer Supertype (`fs_kernel_types::contract_name::CheckedName`) - checked once, an object from
//! there on. The six keys are declared by one macro; only their form differs.

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;

/// The longest key of this contract, in bytes.
pub const ACTOR_KEY_MAX: usize = 128;

/// One part between dots: a lower-case letter, then `a-z`, `0-9`, single `-`, not at the end.
fn part(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_lowercase())
        && !text.ends_with('-')
        && !text.contains("--")
        && text
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'))
}

/// One or more parts joined by `.`.
fn dotted(text: &str) -> bool {
    text.split('.').all(part)
}

/// Exactly `<package>.<name>`.
fn package_and_name(text: &str) -> bool {
    text.split_once('.')
        .is_some_and(|(package, name)| part(package) && part(name))
}

fn checked(text: &str, form: fn(&str) -> bool) -> Result<String, TypeProblem> {
    if text.is_empty() {
        Err(TypeProblem::Empty)
    } else if text.len() > ACTOR_KEY_MAX {
        Err(TypeProblem::TooLong)
    } else if !form(text) {
        Err(TypeProblem::Character)
    } else {
        Ok(text.to_owned())
    }
}

macro_rules! key {
    ($(#[$doc:meta])* $name:ident, $form:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl CheckedName for $name {
            fn parse(text: &str) -> Result<Self, TypeProblem> {
                checked(text, $form).map(Self)
            }

            fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

key!(
    /// Pattern: Value Object - the key of a kind of actor, `<package>.<name>` (`core.human`, `de.verein`).
    ActorKindKey,
    package_and_name
);
key!(
    /// Pattern: Value Object - the key of an ability (`can-sign`, `is-ai`).
    AbilityKey,
    dotted
);
key!(
    /// Pattern: Value Object - the key of a state track (`registration`, `tax-status`).
    TrackKey,
    dotted
);
key!(
    /// Pattern: Value Object - the name of a state profile of the subject `actor-state` (`registered`, `non-profit`).
    StateKey,
    dotted
);
key!(
    /// Pattern: Value Object - the key of a home: the module that is the source of truth of an actor (`person`, `group`,
    /// `workflow`: the owning MODULE name as the sheets write it, never a repo or package name). The set of homes grows, so it is a key and not an enum; which keys exist is declared by packages.
    HomeKey,
    dotted
);
key!(
    /// Pattern: Value Object - the key of a translatable text (`actor-kind.core.human`).
    TextKey,
    dotted
);

impl ActorKindKey {
    /// The text of the top kind.
    const TOP: &'static str = "core.actor";

    /// The key of the core kind `person`. Only the KEY stands here; what the kind is, its package says.
    #[must_use]
    pub fn person() -> Self {
        Self("core.person".to_owned())
    }

    /// The key of the core kind `ai`.
    #[must_use]
    pub fn ai() -> Self {
        Self("core.ai".to_owned())
    }

    /// The key of the core kind `profile` (a written-down person).
    #[must_use]
    pub fn profile() -> Self {
        Self("core.profile".to_owned())
    }

    /// The key of the core kind `group`.
    #[must_use]
    pub fn group() -> Self {
        Self("core.group".to_owned())
    }

    /// The one top kind; every other kind extends it, directly or through its parents.
    #[must_use]
    pub fn top() -> Self {
        Self(Self::TOP.to_owned())
    }
}

impl HomeKey {
    /// The key of the home `person`. Only the KEY stands here; the module behind it is declared by its package.
    #[must_use]
    pub fn person() -> Self {
        Self("person".to_owned())
    }

    /// The key of the home `group`.
    #[must_use]
    pub fn group() -> Self {
        Self("group".to_owned())
    }
}
