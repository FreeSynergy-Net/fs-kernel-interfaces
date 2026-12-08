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
//! The rules the table keeps, stated here because every provider must behave the same (checked by `object::proof_kit`, feature `conformance`):
//! 1. `prove` passes the normal door of the owner (profile, budget, rules) like the function it proves; an object the asker
//!    may not see answers exactly like an unknown one.
//! 2. A proof lives seconds and is redeemed ONCE. It is used up only by a redeem that comes from its audience, after the
//!    caller check ran (match or not). A redeem from anyone else, or of an unknown proof, changes nothing.
//! 3. Who may vouch never comes from the proof: the redeemer finds the owner by the KIND of the object through the routing
//!    it was handed at its start, and redeems there.
//! 4. Every refusal of `redeem` is the ONE word [`NOT_SHOWN`]: no redeemer learns which check failed or whether the
//!    object exists.
//! 5. A provider keeps at most a fixed number of live proofs per asker and connection.
//! 6. WHO redeems is read from the link, never from the request ([`Redeem`] has no "I am module X"): the audience check
//!    uses the identity the owner's side holds for the connection. Over a socket that is the peer check; in one process the
//!    link a module is handed at its start is stamped with ITS provider key by the composition root. A redeemer without
//!    such an identity redeems nothing.
//! 7. A proof is made of at least 256 bit from the system's random source, and the table finds it by a hash of its text
//!    (no comparison of secrets byte by byte). [`Proof::new`] taking one character is the value type, not this rule.
//! 8. A proof is never written down. Whoever stores, logs, traces or replays a [`Command`](super::Command) drops its proofs
//!    ([`Command::without_proofs`](super::Command::without_proofs)); a replayed command carries none and asks anew.
//! 9. A proof belongs to ONE parameter of the command ([`Proven`]). The receiver redeems exactly the proof named for a
//!    parameter that declares `sees`, once; a proof for a parameter without `sees` is never redeemed; two proofs for one
//!    parameter, or more than [`PROOFS_MAX`], and the command is refused before any redeem
//!    ([`Command::proof_for`](super::Command::proof_for)).
//!
//! The rows of the conformance kit (built with the table, package OE-3 - it does not land without them, and no tag
//! declares this port stable before): wrong person · a bot with a person's proof · a run seat refused (prove and redeem) ·
//! used twice · too old · another record · another kind · another word · a redeem from a non-audience does NOT use it up ·
//! an unknown proof changes nothing · a provider that does not own the kind is never asked · an unseen object answers like
//! an unknown one (same door, same path, also in timing class) · the cap of live proofs · a stored or replayed command
//! carries no proof · the proof of another parameter is not taken · both link modes.

use fs_types::PersonRef;

use crate::module::{Actor, Refusal};

use super::Proof;

/// The one word of every refusal around a proof (status 403). It says nothing about why.
pub const NOT_SHOWN: &str = "not-shown";

/// The function words a proof can be about. Version 1: `get` alone ("may see this one record") - `list` and `search`
/// of ONE record have no written meaning. A fixed floor inside the set `records.read`: the data of the function sets
/// cannot widen it (a test holds it to a subset of that set). "May delete" is not a proof of this port.
pub const PROVABLE: &[&str] = &["get"];

/// The longest text of a proof, in bytes.
pub const PROOF_MAX: usize = 128;

/// The most proofs one command carries.
pub const PROOFS_MAX: usize = 4;

/// The refusal [`NOT_SHOWN`].
#[must_use]
pub fn not_shown() -> Refusal {
    Refusal::of(NOT_SHOWN, 403, "")
}

/// What a proof is about: ONE object, by kind AND id (an id names no kind), and one word of [`PROVABLE`].
///
/// The fields are private: what [`Sight::new`] checked stays true, nobody writes another word into it afterwards.
///
/// ```compile_fail,E0616
/// fn widen(sight: &mut fs_interfaces::object::Sight) {
///     sight.word = "delete".into();
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Sight {
    kind: String,
    record: String,
    word: String,
}

impl Sight {
    /// The kind of the object.
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The id of the object.
    #[must_use]
    pub fn record(&self) -> &str {
        &self.record
    }

    /// The function word (`get` = may see).
    #[must_use]
    pub fn word(&self) -> &str {
        &self.word
    }

    /// Without the checks of [`Sight::new`]: only for the conformance kit, which plays a hostile redeemer and must ask
    /// an owner about a word `new` refuses. Never public.
    #[cfg(feature = "conformance")]
    pub(crate) fn unchecked(kind: &str, record: &str, word: &str) -> Self {
        Self {
            kind: kind.to_owned(),
            record: record.to_owned(),
            word: word.to_owned(),
        }
    }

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
    sight: Sight,
    audience: String,
}

impl ProofAsk {
    /// What is to be proven.
    #[must_use]
    pub fn sight(&self) -> &Sight {
        &self.sight
    }

    /// The provider key of the module the proof is meant for. Only that module can redeem it.
    #[must_use]
    pub fn audience(&self) -> &str {
        &self.audience
    }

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
///
/// No `==`, like the [`Proof`] inside it, and read only: the fields are private.
///
/// ```compile_fail,E0369
/// fn same(a: &fs_interfaces::object::Redeem, b: &fs_interfaces::object::Redeem) -> bool {
///     a == b
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Redeem {
    proof: Proof,
    expected: Sight,
    actor: Actor,
    person: PersonRef,
}

impl Redeem {
    /// The proof.
    #[must_use]
    pub fn proof(&self) -> &Proof {
        &self.proof
    }

    /// What the redeemer expects: the object its caller named, and the word it needs.
    #[must_use]
    pub fn expected(&self) -> &Sight {
        &self.expected
    }

    /// The actor the redeemer stamped its caller as.
    #[must_use]
    pub fn actor(&self) -> Actor {
        self.actor
    }

    /// The person the redeemer stamped its caller as.
    #[must_use]
    pub fn person(&self) -> &PersonRef {
        &self.person
    }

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
