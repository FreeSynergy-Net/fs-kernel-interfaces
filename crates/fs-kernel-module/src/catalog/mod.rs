//! The ONE typed `catalog/commands.json` of a module: [`ModuleCatalog`], read by [`ModuleCatalog::parse`] and written by
//! [`ModuleCatalog::to_json`], so the writer (fs-blueprint) and every reader share one type.
//!
//! Pattern: Value Object + Parse-once at the edge (replaces the Tolerant Reader `read_commands`/`read_kinds`); the same family as `FormEntry` of
//! fs-kernel-interfaces. Deviation: the refusal is STRICT at every level (an unknown key is refused, fail closed), so a new key is a new
//! `catalog_version`, released with the reader that knows it, and a module that needs it `requires` the matching starter or host.
//!
//! `catalog_version` is the version of the SHAPE; the optional `version` is the module's own version; `contract_version` is the contract's.
//! There is no old shape: the inline help (`help.text` as a map) is refused with `catalog-old-inline-help`.

mod command;
mod declare;
mod document;
mod field;
mod grant_fields;
mod grants;
mod help;
mod kind;
mod kind_rows;
mod limits;
mod module_catalog;
mod param;
mod parse;
mod problem;
mod projections;
mod rows;
mod sees;
mod stamp;
mod top_rows;
mod value_kinds;
mod version;
mod words;

pub use command::{CallerLimit, CatalogBlob, CatalogCommand};
pub use field::CatalogField;
pub use grants::CatalogGrant;
pub use help::HelpRef;
pub use kind::CatalogKind;
pub use kind_rows::{AiAccess, CatalogAbsent, CatalogRule, CatalogSet, CatalogWordFact, FormRef};
pub use limits::SeesLimits;
pub use param::{CatalogChoice, CatalogParam, DefaultValue};
pub use problem::CatalogProblem;
pub use projections::{Projection, ProjectionKind, Projections};
pub use sees::{SeesDecl, SeesKind, SeesSource};
pub use stamp::{StampScope, StampSource};
pub use top_rows::OwnerNeed;
pub use value_kinds::{CheckerMissing, ValueKindGraph};
pub use version::CatalogVersion;
pub use words::{
    ActivityWord, CallText, ChoiceWord, LimitCount, MarkerLine, NotAWord, ParamPath, ScopeWord,
    SecretMark, SetName, TextName,
};

pub(crate) use grants::{FieldFact, check_grants};
pub use module_catalog::ModuleCatalog;
pub(crate) use rows::{commands_in, kinds_in};
