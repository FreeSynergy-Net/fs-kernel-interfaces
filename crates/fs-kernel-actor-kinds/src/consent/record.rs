//! The record a door stores, what the checker presents, and the refusal codes.
//!
//! Pattern: Value Object + Specification - [`ConsentRecord::matches`] is a pure rule; the lookup, the spending and the
//! standing of the consenter are the door's.

use fs_kernel_types::contract_name::CommandKey;
use fs_kernel_types::{PersonRef, Utc};

use super::{ArgsDigest, RunName, StepName};

/// Why a proof id was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProofIdError {
    /// All sixteen bytes are zero: no random source made this.
    AllZero,
}

/// Pattern: Value Object - the random 128-bit id of a proof. The door draws the bytes; there is no way to make one from a
/// text of a face. Debug prints only the first four bytes.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProofId([u8; 16]);

impl ProofId {
    /// An id from sixteen random bytes the caller drew (this crate has no random source).
    ///
    /// # Errors
    /// `AllZero` for sixteen zero bytes.
    pub fn from_bytes(bytes: [u8; 16]) -> Result<Self, ProofIdError> {
        if bytes == [0; 16] {
            Err(ProofIdError::AllZero)
        } else {
            Ok(Self(bytes))
        }
    }

    /// The bytes, for the door's store.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }

    fn prefix(&self) -> String {
        super::digest::hex_prefix(&self.0)
    }
}

impl std::fmt::Debug for ProofId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ProofId({}..)", self.prefix())
    }
}

impl std::fmt::Display for ProofId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}..", self.prefix())
    }
}

/// Why a consent was refused. The text names the code only, never an argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConsentRefusal {
    /// No proof, or an unknown id (the door's lookup answers this).
    Missing,
    /// Another word, version, arguments, run, step or revision.
    Mismatch,
    /// The proof was used already (the door's store answers this).
    Spent,
    /// The proof is past its expiry.
    Expired,
    /// The consenter is no longer the root initiator or has lost the right (the door answers this).
    Standing,
}

impl ConsentRefusal {
    /// The text name of the code.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Missing => "consent-missing",
            Self::Mismatch => "consent-mismatch",
            Self::Spent => "consent-spent",
            Self::Expired => "consent-expired",
            Self::Standing => "consent-standing",
        }
    }
}

impl std::fmt::Display for ConsentRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for ConsentRefusal {}

/// Pattern: Value Object - what the checker presents at the call of a command that needs consent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsentAsk {
    /// The word called.
    pub word: CommandKey,
    /// The version of the package of the word.
    pub version: semver::Version,
    /// The digest of the arguments of this call.
    pub args: ArgsDigest,
    /// The run.
    pub run: RunName,
    /// The step of the run.
    pub step: StepName,
    /// The revision of the run the call is made at.
    pub revision: u64,
}

/// Pattern: Value Object - the data the door stores for one proof id. Authenticity and single use are the door's state.
#[derive(Clone, PartialEq, Eq)]
pub struct ConsentRecord {
    /// The random id the door handed out.
    pub id: ProofId,
    /// The word the person saw.
    pub word: CommandKey,
    /// The version of the package of the word.
    pub version: semver::Version,
    /// The digest of the exact arguments the person saw.
    pub args: ArgsDigest,
    /// The run.
    pub run: RunName,
    /// The step of the run.
    pub step: StepName,
    /// The revision of the run at issue.
    pub revision: u64,
    /// The person who agreed, in person.
    pub consenter: PersonRef,
    /// When the door issued the proof (its clock).
    pub issued: Utc,
    /// When the proof ends.
    pub expires: Utc,
}

impl ConsentRecord {
    /// The person who agreed; the door compares this person with the run's root initiator and checks their CURRENT rights
    /// (`Standing`).
    #[must_use]
    pub fn consenter(&self) -> &PersonRef {
        &self.consenter
    }

    /// Does this record fit what is asked at the call? Pure: no store, no spending, no standing.
    ///
    /// # Errors
    /// `Mismatch` for any differing word, version, digest, run, step or revision; `Expired` when `now` is at or after
    /// `expires`. `Missing`, `Spent` and `Standing` are the door's.
    pub fn matches(&self, ask: &ConsentAsk, now: Utc) -> Result<(), ConsentRefusal> {
        let same = self.word == ask.word
            && self.version == ask.version
            && self.args == ask.args
            && self.run == ask.run
            && self.step == ask.step
            && self.revision == ask.revision;
        if !same {
            Err(ConsentRefusal::Mismatch)
        } else if now >= self.expires {
            Err(ConsentRefusal::Expired)
        } else {
            Ok(())
        }
    }
}

impl std::fmt::Debug for ConsentRecord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // No argument, no person, no full digest.
        write!(
            f,
            "ConsentRecord({:?} {}@{} {:?} run {} step {} revision {})",
            self.id, self.word, self.version, self.args, self.run, self.step, self.revision
        )
    }
}

impl std::fmt::Display for ConsentRecord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "consent {} {}@{}", self.id, self.word, self.version)
    }
}
