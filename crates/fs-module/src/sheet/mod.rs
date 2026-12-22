//! `read_sheet`: a module's `commands.toml` (the sheet) read ONCE into a typed [`Sheet`], by one reader, for every host side (the installer, the host and the build tool read the same words from the same place).
//!
//! Pattern: Parse, don't validate (the sheet is read once into `Sheet`, everything else asks the object) over Adapter (the word tables in `tables` are the only place that knows the TOML keys).
//!
//! A module folder needs no `service` for this: a sheet module has a `commands.toml` and nothing else to run. The commands and kinds are read by the same readers as `commands.json` ([`crate::read_commands`], [`crate::read_kinds`]); only the shape of the file differs.

mod field_row;
mod fields;
mod kinds_known;
mod limits;
mod model;
mod names;
mod problem;
mod read;
mod resolve;
mod set_checks;
mod tables;
mod vault;

pub use limits::{
    SHEET_BYTES_MAX, SHEET_COMMANDS_MAX, SHEET_DEPTH_MAX, SHEET_EXTENDS_MAX, SHEET_FIELDS_MAX,
    SHEET_KINDS_MAX,
};
pub use model::{ModuleNeed, OldKey, ParentPin, ResolvedKind, Sheet, SheetKind};
pub use names::{ContractName, Digest, HostNeed, KindLabel, ModuleName, RightsName, Version};
pub use problem::SheetProblem;
pub use read::{read_sheet, read_sheet_with};
