//! `PersonLookup`: the small door a consumer (calendar, groups, events) uses to find, propose and show a person.
//!
//! Pattern: Role Interface – the part of the directory a consumer needs.
//!
//! [`PersonDirectory`](crate::PersonDirectory) EXTENDS this trait (supertrait): a consumer asks `PersonLookup`, a
//! provider implements the directory and names the lookup once with [`impl_person_lookup!`](crate::impl_person_lookup).
//! Files: `role.rs` (the trait), `answer.rs` (`AddressMatch`, the ONE place that decides what several matches
//! mean), `excerpt.rs` (`DisplayExcerpt`), `bridge.rs` (the helpers behind `impl_person_lookup!`).

mod answer;
mod bridge;
mod excerpt;
mod role;

pub use answer::AddressMatch;
#[doc(hidden)]
pub use bridge::{__async_trait, display_of, find_by_address_of, propose_of};
pub use excerpt::DisplayExcerpt;
pub use role::PersonLookup;
