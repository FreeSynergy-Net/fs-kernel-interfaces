//! ONE registry type for every category of variants.
//!
//! Pattern: Registry (`coding.md` section 2) - the type lives in the leaf crate `fs-kernel-registry` (std only), so a
//! contract or a tool can use it without this crate; this module keeps the path `object::registry` for everyone else.

pub use fs_kernel_registry::{Keyed, Refused, Registry};
