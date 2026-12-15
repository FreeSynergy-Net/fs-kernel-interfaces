//! Pattern: Repository + Registry – a catalog is a collection of descriptions behind ONE trait; each kind of catalog
//! (software first; movies, medicine, resources later) is one object in a registry.
//!
//! The contract `catalogs`. A catalog holds DESCRIPTIONS; the things themselves live in their module. The six verbs
//! of [`Catalog`] are the same for every kind. A kind adds its own typed view on top (for software:
//! [`software::SoftwareCatalog`]) and names the standard it follows (software: `AppStream` collection metadata).
//!
//! Deliberately NOT here: reading or writing a file format (an [`Exchange`] object of the kind does that), building or
//! publishing packages (fs-release), installing them (the store). Later kinds are not built here; the door is the
//! registry of [`CatalogKind`].

mod catalog;
#[cfg(feature = "conformance")]
pub mod conformance;
mod delta;
mod entry;
mod exchange;
mod feed;
mod fresh;
mod kind;
pub mod open;
mod proofs;
mod query;
pub use fs_kernel_registry as registry;
pub mod software;
mod source;
pub mod themes;
mod translated;
mod trust;

pub use catalog::{Catalog, CatalogError, Imported};
pub use delta::Delta;
pub use entry::{Entry, EntryId};
pub use exchange::{Exchange, Reading, Skipped};
pub use feed::{
    FeedRound, FeedSink, Grants, ImportNotice, KeptLastGood, PERMIT_PROFILE, PLACE_OUTSIDE,
    PlaceName, SourceFeed, WATCH_NOT_SERVED, Watching, attach,
};
pub use fresh::{Floor, Memory, freshness};
pub use kind::CatalogKind;
pub use proofs::{FileName, NameRefusal, NoProofs, ProofFault, Proofs};
pub use query::{Listing, Page, Query};
pub use source::{Source, SourceId};
pub use translated::{Line, Prose, Translated};
pub use trust::{Claims, Fetched, Seen, SourceTrust, TrustRefusal, Vouched};
