//! The contract of formats: what a package declares, and how the type of a thing is found out.
//!
//! Pattern: Canonical Data Model with Adapters in a Registry – every format is ONE adapter between its bytes and our
//! model; nobody converts format to format. This leaf holds the part that is plain data and plain questions:
//! the declaration ([`FormatSpec`], [`ServiceSpec`]), what was found out about a thing ([`Finding`]) and the two
//! families that find it out ([`Sniffer`] for bytes and names, [`Probe`] for addresses). Deviation: the adapter trait
//! itself (`Format`: bytes to commands, tree to bytes) lives in `fs-kernel-interfaces` (it needs `Context` and `Tree`), and
//! what names packages (`Asked`, `Answer`) lives in `fs-kernel-catalogs`; this crate needs neither.
//!
//! The key of everything is the media type (IANA, RFC 6838; for formats without one the freedesktop shared-mime-info
//! name; for an address scheme `x-scheme-handler/<scheme>`). No word of ours names a format.
//!
//! Nothing here reads a file, opens a connection or parses an address: the caller hands in a bounded [`Sample`] or an
//! [`Address`] it has already parsed with a real parser, and a probe reaches the network only through the ONE
//! [`Fetcher`] it is handed.

mod declared;
mod directory;
mod find;
mod graph;
mod media;
mod probe;

#[cfg(feature = "conformance")]
pub mod conformance;

/// The registry leaf, re-exported so an adapter needs one import.
pub use fs_kernel_registry as registry;

pub use declared::{Declared, FormatSpec, HostPattern, ServiceSpec, SpecFault};
pub use directory::{DirectorySource, Loaded};
pub use find::{Candidate, Evidence, Finding, HEAD_LIMIT, Sample, Sniffer};
/// The shapes of a declaration are keys of kinds. The type lives with the other checked names in `fs-kernel-types`; re-exported so an
/// adapter needs one import.
pub use fs_kernel_types::contract_name::{CheckedName, KindKey};
pub use graph::{
    Assignments, AttachRefused, Capability, Choice, FamilyKey, FormatGraph, FormatNode, Formats,
    Limits, Merge, NodeKey, Order,
};
pub use media::{Ending, FeatureName, Openness};
pub use probe::{Address, Fetched, Fetcher, NotFetched, Probe};
