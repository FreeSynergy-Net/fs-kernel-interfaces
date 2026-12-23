//! How a `PersonDirectory` provider fills in its `PersonLookup` supertrait: one decision, no copied code.
//!
//! Pattern: Template Method (the three lookup answers are derived from the directory's own three methods
//! `views_at_address`, `propose_in` and `resolve`; a provider writes one line, [`impl_person_lookup!`]).
//!
//! A supertrait cannot get default methods from its subtrait in Rust, so each provider names the impl once.
//! The macro expands to calls of the functions below; what several matches mean is decided by
//! [`AddressMatch::from_views`], what to show by [`DisplayExcerpt::of_view`], and nowhere else.

use super::{AddressMatch, DisplayExcerpt};
use crate::person_directory_v1::{
    ContactAddress, PersonDirectory, PersonRef, ProposeEntry, Resolved, Result,
};

#[doc(hidden)]
pub use async_trait::async_trait as __async_trait;

/// `PersonLookup::find_by_address` on top of `PersonDirectory::views_at_address`.
///
/// # Errors
/// The error of the directory.
pub async fn find_by_address_of<D: PersonDirectory + ?Sized>(
    dir: &D,
    address: &ContactAddress,
) -> Result<AddressMatch> {
    Ok(AddressMatch::from_views(
        dir.views_at_address(address).await?,
    ))
}

/// `PersonLookup::propose` on top of `PersonDirectory::propose_in` (no batch). A known unique address returns its
/// person, an unknown one is proposed, an ambiguous one is refused (nothing is picked, nothing is created).
///
/// # Errors
/// `Error::AmbiguousAddress`, or the error of the directory.
pub async fn propose_of<D: PersonDirectory + ?Sized>(
    dir: &D,
    entry: &ProposeEntry,
) -> Result<PersonRef> {
    if let Some(address) = &entry.address
        && let Some(person) = find_by_address_of(dir, address)
            .await?
            .existing_for(address)?
    {
        return Ok(person);
    }
    dir.propose_in(entry, None).await
}

/// `PersonLookup::display` on top of `PersonDirectory::resolve`.
///
/// # Errors
/// The error of the directory.
pub async fn display_of<D: PersonDirectory + ?Sized>(
    dir: &D,
    person: &PersonRef,
) -> Result<Option<DisplayExcerpt>> {
    Ok(match dir.resolve(person).await? {
        Resolved::Found(view) => Some(DisplayExcerpt::of_view(&view)),
        _ => None,
    })
}

/// Implement `PersonLookup` for a `PersonDirectory` provider in one line.
///
/// `impl_person_lookup!(MyDirectory);` or, for a generic provider,
/// `impl_person_lookup!([D: PersonDirectory] SlowDirectory<D>);`.
#[macro_export]
macro_rules! impl_person_lookup {
    ([$($generics:tt)*] $ty:ty) => {
        #[$crate::person_lookup::__async_trait]
        impl<$($generics)*> $crate::PersonLookup for $ty {
            async fn find_by_address(
                &self,
                address: &$crate::ContactAddress,
            ) -> $crate::Result<$crate::AddressMatch> {
                $crate::person_lookup::find_by_address_of(self, address).await
            }
            async fn propose(
                &self,
                entry: &$crate::ProposeEntry,
            ) -> $crate::Result<$crate::PersonRef> {
                $crate::person_lookup::propose_of(self, entry).await
            }
            async fn display(
                &self,
                person: &$crate::PersonRef,
            ) -> $crate::Result<Option<$crate::DisplayExcerpt>> {
                $crate::person_lookup::display_of(self, person).await
            }
        }
    };
    ($ty:ty) => {
        $crate::impl_person_lookup!([] $ty);
    };
}
