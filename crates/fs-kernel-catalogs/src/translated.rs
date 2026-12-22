//! Pattern: Facade – the language map of the catalogs IS the text object of `fs-kernel-types` (it moved down there, so that
//! every program has it); this module keeps the old paths.
//!
//! A text out of a source's file passes the door of the basic types once, in the reader; what the door refuses is
//! reported as skipped, never shown. The catalog carries ALL languages – which one a person reads is their setting,
//! asked with [`Translated::show`], which also says what it chose.

pub use fs_kernel_types::{Line, Prose, Translated};
