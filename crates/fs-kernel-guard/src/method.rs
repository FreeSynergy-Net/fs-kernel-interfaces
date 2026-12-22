//! The nine words of the guard's signed protocol.
//!
//! Pattern: State (a closed set, one file): the words are a fact of the contract, shared by every signer (the device side) and every verifier, because
//! each word goes into the bytes a device signs. A closed enum, not a registry, and NOT `non_exhaustive` on purpose: a new word is a new release, and a verifier that
//! matches on it must not compile until it has decided what to do with the new word (a wildcard arm would let it fall through silently).

/// Pattern: State - the method a device proof is for. `as_str` is the word INSIDE the signed bytes (context, engine identity, METHOD, signer, count,
/// arguments, nonce); renaming one breaks every signature made for it, so `tests/method.rs` pins all nine words.
///
/// Every method is signed by a device of the owner (a proof of a person). `Decide` belongs to the messenger's action (`MessageAction.decide`) and is signed with
/// the same layout; `AddDevice` and `RemoveDevice` are local enrolment, not served as `guard.*` commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GuardMethod {
    /// `Guard.invite`.
    Invite,
    /// `Guard.release`.
    Release,
    /// `Guard.revoke`.
    Revoke,
    /// `Guard.stop`.
    Stop,
    /// `Guard.reopen`.
    Reopen,
    /// `MessageAction.decide` (the messenger's action, signed with the same layout).
    Decide,
    /// `Guard.uninvite`.
    Uninvite,
    /// Local enrolment: add a device key.
    AddDevice,
    /// Local enrolment: take a device key away.
    RemoveDevice,
}

/// Pattern: Value Object - the word of a `guard.<word>` command the guard serves (never a bare string a caller must interpret).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ServedWord(&'static str);

impl ServedWord {
    /// The word, as it is written after `guard.`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        self.0
    }
}

impl std::fmt::Display for ServedWord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

/// Pattern: Result Object - a word that is none of the nine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownMethod;

impl std::fmt::Display for UnknownMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("not a method of the guard")
    }
}

impl std::error::Error for UnknownMethod {}

impl GuardMethod {
    /// Every method, in the order of the signed protocol's description.
    pub const ALL: [Self; 9] = [
        Self::Invite,
        Self::Release,
        Self::Revoke,
        Self::Stop,
        Self::Reopen,
        Self::Decide,
        Self::Uninvite,
        Self::AddDevice,
        Self::RemoveDevice,
    ];

    /// Its word in the signed bytes.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Invite => "invite",
            Self::Release => "release",
            Self::Revoke => "revoke",
            Self::Stop => "stop",
            Self::Reopen => "reopen",
            Self::Decide => "decide",
            Self::Uninvite => "uninvite",
            Self::AddDevice => "addDevice",
            Self::RemoveDevice => "removeDevice",
        }
    }

    /// The method with the word `word` (exactly the signed spelling).
    ///
    /// # Errors
    /// [`UnknownMethod`]: the word is none of the nine.
    pub fn parse(word: &str) -> Result<Self, UnknownMethod> {
        Self::ALL
            .into_iter()
            .find(|m| m.as_str() == word)
            .ok_or(UnknownMethod)
    }

    /// The `guard.<word>` command the guard serves for this method; `None` for the methods that are not served as guard commands: `Decide` (the messenger's
    /// action) and the two local enrolments. The ONE place that list is kept.
    #[must_use]
    pub const fn served_word(self) -> Option<ServedWord> {
        match self {
            Self::Invite
            | Self::Release
            | Self::Revoke
            | Self::Stop
            | Self::Reopen
            | Self::Uninvite => Some(ServedWord(self.as_str())),
            Self::Decide | Self::AddDevice | Self::RemoveDevice => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::GuardMethod;

    /// An exhaustive match WITHOUT a wildcard: a new variant does not compile until it has a row here (and so a place in `ALL`).
    fn row(method: GuardMethod) -> usize {
        match method {
            GuardMethod::Invite => 0,
            GuardMethod::Release => 1,
            GuardMethod::Revoke => 2,
            GuardMethod::Stop => 3,
            GuardMethod::Reopen => 4,
            GuardMethod::Decide => 5,
            GuardMethod::Uninvite => 6,
            GuardMethod::AddDevice => 7,
            GuardMethod::RemoveDevice => 8,
        }
    }

    #[test]
    fn all_lists_every_method_once_in_row_order() {
        for (at, method) in GuardMethod::ALL.into_iter().enumerate() {
            assert_eq!(row(method), at);
        }
    }
}
