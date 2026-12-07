//! Pattern: Registry (`coding.md` section 2) - the leaf crate with the one registry type; see [`Registry`].

mod registry;

pub use registry::{Keyed, Refused, Registry};
