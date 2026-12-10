//! `PersonLookup`: the small door a consumer (calendar, groups, events) uses to find, propose and show a person.
//!
//! Pattern: Role Interface – the part of the directory a consumer needs.
//!
//! Every [`PersonDirectory`](crate::PersonDirectory) is a `PersonLookup` (blanket bridge in `bridge.rs`), so a
//! consumer asks this trait and a provider implements only the directory. Nothing of `person_directory_v1` changes.
//! Files: `role.rs` (the trait), `answer.rs` (`AddressMatch`, the ONE place that decides what several matches
//! mean), `excerpt.rs` (`DisplayExcerpt`), `bridge.rs` (the blanket impl).

mod answer;
mod bridge;
mod excerpt;
mod role;

pub use answer::AddressMatch;
pub use excerpt::DisplayExcerpt;
pub use role::PersonLookup;
