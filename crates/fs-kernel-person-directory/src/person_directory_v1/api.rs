//! The trait `PersonDirectory` and its capability identifiers.
//!
//! Pattern: Repository (trait) with Null Object (methods that are not overridden are `Unsupported`).

use super::{
    Candidate, Capabilities, ContactAddress, DirectoryChange, Error, Excerpt, ExcerptField,
    ObjectId, Page, PersonRef, PersonView, Place, ProposeEntry, Reference, Resolved, Result,
    Suggest,
};
use crate::person_lookup::PersonLookup;
use async_trait::async_trait;

/// The explicit "not possible" of a method that is not overridden.
///
/// # Errors
/// Always `Error::Unsupported` with the capability identifier.
pub fn not_possible<T>(capability: &str) -> Result<T> {
    Err(Error::Unsupported {
        capability: capability.to_owned(),
        reason: "this provider does not offer it".to_owned(),
    })
}

/// Capability identifiers of this part (wording for `capabilities`, the manifest and `people.capnp`). `person.read`
/// and `person.find` exist already (people.capnp); new: `person.pick`, `person.propose`, `person.excerpt`. Members
/// of groups are not here (only fs-groups, `GroupMembers::members_of`), so there is no `cardgroup.read` either.
pub const CAPABILITIES: &[&str] = &[
    "person.read",
    "person.find",
    "person.pick",
    "person.propose",
    "person.excerpt",
];

/// Pattern: Repository (Null Object), extends the role interface [`PersonLookup`] (supertrait) - the people directory:
/// resolve references, name the asking person, suggest people for a picker, create unknown ones as "proposed",
/// deliver an excerpt for the printout. This trait does not list members of groups (only fs-groups,
/// `GroupMembers::members_of`).
///
/// Target v1 (ADR 0045). Who asks is a property of the provider (the asking person), not a parameter; `asker`
/// makes it readable.
#[async_trait]
pub trait PersonDirectory: PersonLookup + Send + Sync {
    /// What this provider can do, per identifier of [`CAPABILITIES`].
    fn capabilities(&self) -> Capabilities;

    /// `person.read`: the current view of a reference.
    async fn resolve(&self, person: &PersonRef) -> Result<Resolved>;
    /// `person.read`: the asking person from the "me" profile (People O11). Purpose: "assign to me" in tasks and the
    /// own profile for groups. `None` = not signed in or no "me" card set (the display then says "set your card");
    /// not an error.
    async fn asker(&self) -> Result<Option<PersonRef>>;
    /// `person.read`: many at once (lists, grids). The answer has EXACTLY the length and order of the input
    /// (duplicates allowed); the provider names a maximum length (limited by the socket).
    async fn resolve_many(&self, people: &[PersonRef]) -> Result<Vec<Resolved>>;
    /// `person.read`: changes since `since` (`None` = from now on), oldest first, for the caches of consumers.
    /// `size == 0` is `Invalid`. `next` is always `Some` (the place to continue, also on an empty page; unlike
    /// elsewhere in `Page`); restoring from the trash reports `ChangeKind::Restored`.
    async fn changes(&self, since: Option<&Place>, size: usize) -> Result<Page<DirectoryChange>>;
    /// `person.find`: all entries at exactly this address as views (compared by the rule in `ContactAddress`);
    /// `PersonLookup::find_by_address` is the consumer's one-answer form built on this. Several are possible
    /// (profiles of the same person, ADR 0058). Order: `Confirmed` before `Proposed`, then `Person` before
    /// `Profile`, then oldest first. Deleted and unshared entries are missing.
    async fn views_at_address(&self, address: &ContactAddress) -> Result<Vec<PersonView>>;
    /// `person.pick`: suggestions for the person picker; order = rank. `limit == 0` or over 50 is `Invalid`.
    async fn suggest(&self, query: &Suggest) -> Result<Vec<Candidate>>;

    /// `person.propose`: open a batch for a bulk proposal; in a `CompositeDirectory` it goes to the first member
    /// with `person.propose`, and the id is valid only at the provider that issued it (mass import, migration;
    /// ADR 0085 section 1). The id is that of the bulk proposal which the human confirms as a whole or one by one
    /// (ADR 0058).
    async fn open_batch(&self, _origin: &Reference) -> Result<ObjectId> {
        not_possible("person.propose")
    }
    /// `person.propose`: propose into an open batch (`PersonLookup::propose` is the form without a batch).
    /// Create an entry in the state `Proposed`, optionally in an open batch. When the address is already known, the
    /// existing reference comes back (the first of `views_at_address`) and nothing is created; the consumer form
    /// `PersonLookup::propose` refuses an ambiguous address instead of taking the first. Nothing is ever linked to
    /// an existing person without asking.
    async fn propose_in(
        &self,
        _entry: &ProposeEntry,
        _batch: Option<ObjectId>,
    ) -> Result<PersonRef> {
        not_possible("person.propose")
    }
    /// `person.excerpt`: the excerpt of the requested fields now (ADR 0085 section 3, data minimisation section 4).
    /// An empty field list is `Invalid`; deleted, unshared or unknown: `Error::NoExcerpt` with a reason (on
    /// `Unknown` a `CompositeDirectory` asks the next member).
    async fn excerpt(&self, _person: &PersonRef, _fields: &[ExcerptField]) -> Result<Excerpt> {
        not_possible("person.excerpt")
    }
}
