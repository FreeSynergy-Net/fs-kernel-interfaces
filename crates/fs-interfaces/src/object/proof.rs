//! A proof of sight: how a module learns "may THIS caller see that object of another module" without acting as the caller.
//!
//! Pattern: Capability as a proof (object-capability; in OAuth words an opaque token with Token Introspection, RFC 7662).
//! The OWNER of an object hands the asker of its connection a short-lived [`Proof`]; the asker attaches it to a command for
//! another module; that module REDEEMS it at the owner ([`Redeem`]) and gets one fact back ([`Sight`]) or one refusal.
//! Deviation from RFC 7662: no HTTP and no authorization server - the issuer is the owning module; and the comparison with
//! the caller is made BY the owner, so no redeemer learns for whom a proof was.
//!
//! Deliberately NOT here: seat forwarding ("act as the caller" - it would give every module the caller's whole power
//! everywhere), a proof for anything but seeing ([`PROVABLE`]), proofs for a run (a run id is local to one process;
//! version 1 refuses every run seat), the table that issues and redeems (it lives ONCE in `fs_rpc::Guarded`).
//!
//! The rules the table keeps, stated here because every provider must behave the same ([`conformance`](crate::conformance)):
//! 1. `prove` passes the normal door of the owner (profile, budget, rules) like the function it proves; an object the asker
//!    may not see answers exactly like an unknown one.
//! 2. A proof lives seconds and is redeemed ONCE. It is used up only by a redeem that comes from its audience, after the
//!    caller check ran (match or not). A redeem from anyone else, or of an unknown proof, changes nothing.
//! 3. Who may vouch never comes from the proof: the redeemer finds the owner by the KIND of the object through the routing
//!    it was handed at its start, and redeems there.
//! 4. Every refusal of `redeem` is the ONE word [`NOT_SHOWN`]: no redeemer learns which check failed or whether the
//!    object exists.
//! 5. A provider keeps at most a fixed number of live proofs per asker and connection.

use std::fmt;

use fs_types::PersonRef;

use crate::module::{Actor, Refusal};

/// The one word of every refusal around a proof (status 403). It says nothing about why.
pub const NOT_SHOWN: &str = "not-shown";

/// The function words a proof can be about: the words of the set `records.read`, and no other. A fixed floor: the data
/// of the function sets cannot widen it (a test compares the two). "May delete" is not a proof of this port.
pub const PROVABLE: [&str; 3] = ["get", "list", "search"];

/// The longest text of a proof, in bytes.
pub const PROOF_MAX: usize = 128;

/// The refusal [`NOT_SHOWN`].
#[must_use]
pub fn not_shown() -> Refusal {
    Refusal::of(NOT_SHOWN, 403, "")
}

/// Pattern: Value Object (opaque) - the text of a proof. It tells nothing by itself; `Debug` never prints it.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Proof(String);

impl Proof {
    /// A proof from its text: 1 to [`PROOF_MAX`] visible ASCII characters, else `None`.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let fits = !text.is_empty() && text.len() <= PROOF_MAX;
        (fits && text.bytes().all(|b| b.is_ascii_graphic())).then(|| Self(text.to_owned()))
    }

    /// The text, for the wire and for the owner's table. Never for a log.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Proof {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Proof(..)")
    }
}

/// What a proof is about: ONE object, by kind AND id (an id names no kind), and one word of [`PROVABLE`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Sight {
    /// The kind of the object.
    pub kind: String,
    /// The id of the object.
    pub record: String,
    /// The function word (`get` = may see).
    pub word: String,
}

impl Sight {
    /// A sight of `record` of `kind` for `word`.
    ///
    /// # Errors
    /// `unprovable-word` 400: `word` is not one of [`PROVABLE`]; `bad-arguments` 400: an empty kind or record.
    #[allow(clippy::result_large_err)]
    pub fn new(kind: &str, record: &str, word: &str) -> Result<Self, Refusal> {
        if !PROVABLE.contains(&word) {
            return Err(Refusal::of("unprovable-word", 400, word));
        }
        if kind.is_empty() || record.is_empty() {
            return Err(Refusal::of(
                "bad-arguments",
                400,
                "kind and record are needed",
            ));
        }
        Ok(Self {
            kind: kind.to_owned(),
            record: record.to_owned(),
            word: word.to_owned(),
        })
    }
}

/// Pattern: Parameter Object - what the asker asks of the owner: a proof of this sight, meant for this audience.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ProofAsk {
    /// What is to be proven.
    pub sight: Sight,
    /// The provider key of the module the proof is meant for. Only that module can redeem it.
    pub audience: String,
}

impl ProofAsk {
    /// A proof of `sight` for the module `audience`.
    #[must_use]
    pub fn new(sight: Sight, audience: &str) -> Self {
        Self {
            sight,
            audience: audience.to_owned(),
        }
    }
}

/// Pattern: Parameter Object - what a module hands the owner to redeem a proof: the proof, what it expects it to prove,
/// and its own stamp of ITS caller.
///
/// `actor` and `person` are a STATEMENT of the redeemer, not a proof - allowed only because the owner uses them to
/// refuse, never to grant: a proof issued to a person is not redeemed for a bot, nor for another person. That stops a bot
/// from using a person's proof through an honest module; a dishonest redeemer is not stopped by it. Nothing else of a
/// context is sent (no system id, no name, no claimed program), and nothing rebuilds a context from it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Redeem {
    /// The proof.
    pub proof: Proof,
    /// What the redeemer expects: the object its caller named, and the word it needs.
    pub expected: Sight,
    /// The actor the redeemer stamped its caller as.
    pub actor: Actor,
    /// The person the redeemer stamped its caller as.
    pub person: PersonRef,
}

impl Redeem {
    /// Redeem `proof` for `expected`, as seen from a caller stamped `actor` / `person`.
    #[must_use]
    pub fn new(proof: Proof, expected: Sight, actor: Actor, person: PersonRef) -> Self {
        Self {
            proof,
            expected,
            actor,
            person,
        }
    }
}
