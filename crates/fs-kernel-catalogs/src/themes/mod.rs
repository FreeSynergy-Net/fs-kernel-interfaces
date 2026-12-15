//! The theme contract: a catalog KIND beside `software`.
//!
//! Pattern: Repository + Registry - a theme (style, icon set, font, motion, sound) is found by name; a registry lists
//! names and loads one, readers of folders are adapters behind [`ThemeRegistry`]. Moved here from `fs-components-styles`
//! (which re-exports it); the built-in `StyleId`, the `Style` data and the folder reader stay there.
//!
//! Deliberately NOT here: reading CSS, the style stack, any folder or file access, any window crate.

mod kind;
mod layered;
mod memory;
mod name;
mod reference;
mod registry;

pub use kind::{Resolution, ThemeKind};
pub use layered::Layered;
pub use memory::MemoryRegistry;
pub use name::{StyleName, is_valid_name};
pub use reference::{Origin, ThemeRef};
pub use registry::{ThemeError, ThemeFile, ThemeRegistry};
