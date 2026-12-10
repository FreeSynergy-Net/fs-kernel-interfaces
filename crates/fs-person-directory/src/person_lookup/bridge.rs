//! Every `PersonDirectory` is a `PersonLookup`.
//!
//! Pattern: Adapter (blanket impl; the lookup role on top of the full directory trait).

use super::{AddressMatch, DisplayExcerpt, PersonLookup};
use crate::person_directory_v1::{
    ContactAddress, PersonDirectory, PersonRef, ProposeEntry, Resolved, Result,
};
use async_trait::async_trait;

#[async_trait]
impl<T: PersonDirectory + ?Sized> PersonLookup for T {
    async fn find_by_address(&self, address: &ContactAddress) -> Result<AddressMatch> {
        let views = PersonDirectory::find_by_address(self, address).await?;
        Ok(AddressMatch::from_views(views))
    }

    async fn propose(&self, entry: &ProposeEntry) -> Result<PersonRef> {
        // Check first, create only on NotKnown (two calls; the real store must refuse inside one transaction).
        if let Some(address) = &entry.address
            && let Some(person) = PersonLookup::find_by_address(self, address)
                .await?
                .existing_for(address)?
        {
            return Ok(person);
        }
        PersonDirectory::propose(self, entry, None).await
    }

    async fn display(&self, person: &PersonRef) -> Result<Option<DisplayExcerpt>> {
        Ok(match PersonDirectory::resolve(self, person).await? {
            Resolved::Found(view) => Some(DisplayExcerpt::of_view(&view)),
            _ => None,
        })
    }
}
