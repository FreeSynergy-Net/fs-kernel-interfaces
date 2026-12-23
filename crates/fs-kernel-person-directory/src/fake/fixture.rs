//! `FakeFixture`: the fake as a `ConformanceFixture`, so the state rules run against it.
//!
//! Pattern: Strategy (the fixture side of the conformance rules, implemented over the fake's mutators).

use super::ids::uuid7_urn;
use super::{Entry, FakeDirectory};
use crate::CompositeDirectory;
use crate::conformance::ConformanceFixture;
use crate::person_directory_v1::{
    Candidate, Capabilities, DirectoryChange, Excerpt, ExcerptField, ObjectId, Page, PersonView,
    Place, ProposeEntry, Resolved, Result, Suggest,
};
use crate::person_directory_v1::{ExcerptValue, PersonArt, PersonDirectory, PersonRef};
use async_trait::async_trait;
use fs_kernel_types::{BasicValue, ContactAddress, Name, Reference};
use std::sync::Arc;

/// Owns a [`FakeDirectory`] and exposes its mutators to the conformance rules.
#[derive(Default)]
pub struct FakeFixture {
    pub directory: FakeDirectory,
}

impl FakeFixture {
    /// A fixture over an empty fake.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A fixture over `directory` (for example [`super::sample`]).
    #[must_use]
    pub fn over(directory: FakeDirectory) -> Self {
        Self { directory }
    }
}

/// The one way a fake gets a confirmed entry with a full-name excerpt (the fixtures share it).
fn add_confirmed_to(
    directory: &FakeDirectory,
    art: PersonArt,
    display: &str,
    address: Option<&str>,
) -> Option<PersonRef> {
    let ms = directory.lock().now().millis();
    let person = PersonRef {
        id: Reference::parse(&uuid7_urn(ms)).ok()?,
        art,
        abzug: None,
    };
    let mut entry = Entry::new(person.clone(), display);
    entry.address = address.and_then(|a| ContactAddress::parse(a).ok());
    entry
        .excerpt
        .push(ExcerptValue::FullName(Name::new(display, &[]).ok()?));
    directory.add(entry);
    Some(person)
}

#[async_trait]
impl ConformanceFixture for FakeFixture {
    fn directory(&self) -> &dyn PersonDirectory {
        &self.directory
    }

    async fn add_confirmed(
        &self,
        art: PersonArt,
        display: &str,
        address: Option<&str>,
    ) -> Option<PersonRef> {
        add_confirmed_to(&self.directory, art, display, address)
    }

    async fn delete(&self, person: &PersonRef) -> bool {
        self.directory.delete(person)
    }

    async fn unshare(&self, person: &PersonRef) -> bool {
        self.directory.unshare(person)
    }

    async fn restore(&self, person: &PersonRef) -> bool {
        self.directory.restore(person)
    }

    async fn merge(&self, from: &PersonRef, into: &PersonRef) -> bool {
        self.directory.merge(from, into)
    }

    async fn rename(&self, person: &PersonRef, display: &str) -> bool {
        self.directory.rename(person, display)
    }

    async fn foreign_book(&self) -> Option<Box<dyn PersonDirectory>> {
        Some(Box::new(FakeDirectory::new().foreign_book()))
    }
}

/// A [`FakeDirectory`] that a fixture and a chain can both hold: every call goes to the shared fake.
///
/// Pattern: Proxy (shared ownership; a provider writes only the difference, the lookup is named once).
pub struct SharedDirectory(pub Arc<FakeDirectory>);

#[async_trait]
impl PersonDirectory for SharedDirectory {
    fn capabilities(&self) -> Capabilities {
        self.0.capabilities()
    }
    async fn resolve(&self, person: &PersonRef) -> Result<Resolved> {
        self.0.resolve(person).await
    }
    async fn asker(&self) -> Result<Option<PersonRef>> {
        self.0.asker().await
    }
    async fn resolve_many(&self, people: &[PersonRef]) -> Result<Vec<Resolved>> {
        self.0.resolve_many(people).await
    }
    async fn changes(&self, since: Option<&Place>, size: usize) -> Result<Page<DirectoryChange>> {
        self.0.changes(since, size).await
    }
    async fn views_at_address(&self, address: &ContactAddress) -> Result<Vec<PersonView>> {
        self.0.views_at_address(address).await
    }
    async fn suggest(&self, query: &Suggest) -> Result<Vec<Candidate>> {
        self.0.suggest(query).await
    }
    async fn open_batch(&self, origin: &Reference) -> Result<ObjectId> {
        self.0.open_batch(origin).await
    }
    async fn propose_in(&self, entry: &ProposeEntry, batch: Option<ObjectId>) -> Result<PersonRef> {
        self.0.propose_in(entry, batch).await
    }
    async fn excerpt(&self, person: &PersonRef, fields: &[ExcerptField]) -> Result<Excerpt> {
        self.0.excerpt(person, fields).await
    }
}

crate::impl_person_lookup!(SharedDirectory);

/// A [`CompositeDirectory`] over one fake: the same state rules run against the chain, the entries are made in the
/// fake behind it.
pub struct CompositeFixture {
    fake: Arc<FakeDirectory>,
    chain: CompositeDirectory,
}

impl CompositeFixture {
    /// A chain of one empty fake.
    #[must_use]
    pub fn new() -> Self {
        let fake = Arc::new(FakeDirectory::new());
        let chain = CompositeDirectory::new(vec![Box::new(SharedDirectory(Arc::clone(&fake)))]);
        Self { fake, chain }
    }
}

impl Default for CompositeFixture {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ConformanceFixture for CompositeFixture {
    fn directory(&self) -> &dyn PersonDirectory {
        &self.chain
    }

    async fn add_confirmed(
        &self,
        art: PersonArt,
        display: &str,
        address: Option<&str>,
    ) -> Option<PersonRef> {
        add_confirmed_to(&self.fake, art, display, address)
    }
}
