//! Pattern: Registry (`coding.md` section 2) - the leaf crate with the one registry type; see [`Registry`].

mod graph;
mod registry;

pub use graph::{Bounds, Graph, GraphRefused};
pub use registry::{Keyed, Refused, Registry};
