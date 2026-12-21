//! Pattern: Repository (typed view) – the software catalog, the first kind of [`Catalog`](crate::Catalog).
//! Standard: `AppStream` collection metadata; what the standard lacks (signature address, pending state, declared
//! targets) stays in `fs:` custom values and `fs-` attributes, as `AppStream` allows.
//!
//! The model in one sentence: a [`Declaration`] says which targets a package WANTS, a [`Cell`] is one wanted
//! (package × version × target), an [`Artifact`] is one cell that EXISTS (hash, signature, mirrors).
//! The build workflow builds the cells that have no artifact and nothing else.

mod artifact;
#[cfg(feature = "link")]
mod by_link;
mod catalog;
mod cell;
mod declaration;
mod declared;
mod ids;
mod offer;
#[cfg(feature = "link")]
mod offer_read;
mod offer_words;
#[cfg(feature = "link")]
mod offer_write;
mod offered;
mod offers;
mod release;
mod requirement;
mod target;

pub use artifact::{Artifact, DestinationId, Mirror, MirrorState, SignatureRef};
#[cfg(feature = "link")]
pub use by_link::{
    ByLink, OFFER_DEPTH, OFFER_FORM, OFFER_KIND, OfferId, REFUSED_NOT_READ, REFUSED_UNKNOWN,
};
pub use catalog::{Published, SoftwareCatalog};
pub use cell::Cell;
pub use declaration::{Declaration, WorkId};
pub use declared::{Declared, DeclaredKind, Uses};
pub use ids::{PackageName, Pre, Stage, Version};
pub use offer::{Offer, Released, Screenshot};
pub use offer_words::{OfferField, OfferPart, TreeProblem};
pub use offered::{OfferRef, Offered, OrderKey, Provenance, TrustName};
pub use offers::{NoCatalog, OfferRefusal, OfferReply, Offers};
pub use release::{Release, VersionOrder};
pub use requirement::{Compare, Requirement};
pub use target::{Arch, PackagerId, TargetId, ToolchainId};
