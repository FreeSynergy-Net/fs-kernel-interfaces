//! The contract `module_v1` of FreeSynergy: what a module service (planning, settings, ...) must do to be drawn and written by a
//! host. It is `FormSource` level 1 (`hello`, `page`, `blob`, `invoke`) with the rules written in `schema/formsource.capnp`.
//!
//! Pattern: Facade - a product half and a test half, split by cargo features that are OFF by default.
//!
//! - Always built (what a module needs at run time): [`read_sheet`] (the `commands.toml`), [`ModuleCatalog`] (the ONE typed `catalog/commands.json`), [`declaration`], the declared values,
//!   [`check_sets`], [`check_param_fields`], [`check_kind_names`], [`check_kind_objects`] and [`ParamSource`].
//! - Feature `conformance` (test equipment): `FormSourceFixture` (what a service under test tells the suite), the module
//!   `conformance` (the 22 rules, run against any fixture; level 2 adds the rules L2-2 to L2-11, level 3 the filter rows W0-W10
//!   and the tree cursor rows TC1-TC6, the people-only revert rows HR0-HR6 with `PeopleOnlyCase`) and `check_leaf_maker`.
//!   It follows the ROWS, not semver: a new row is meant to break every fixture.
//! - Feature `fake` (test equipment, brings `conformance`): `FakeSource` (a small, complete source with example data),
//!   `FakeCore`, `FakeFixture` and `FakeRules`, rules that allow nearly everything. No product build enables it: a crate asks
//!   for it in `[dev-dependencies]` only.
//!
//! It does not depend on `fs-rpc`: an RPC exception is checked by its text (`form-source-<kind>`); the full decoding of the
//! problem is tested by the host.

mod audience;
mod catalog;
#[cfg(feature = "conformance")]
mod condition_kit;
#[cfg(feature = "conformance")]
pub mod conformance;
mod declaration;
mod declared;
mod expect;
#[cfg(feature = "fake")]
mod fake;
#[cfg(feature = "fake")]
mod fake_core;
#[cfg(feature = "fake")]
mod fake_core_ids;
#[cfg(feature = "fake")]
mod fake_core_out;
#[cfg(feature = "fake")]
mod fake_fixture;
#[cfg(feature = "fake")]
mod fake_l2;
#[cfg(feature = "fake")]
mod fake_l2_seat;
#[cfg(feature = "fake")]
mod fake_l2_wire;
#[cfg(feature = "fake")]
mod fake_l2_write;
#[cfg(feature = "fake")]
mod fake_rows;
#[cfg(feature = "fake")]
mod fake_rules;
#[cfg(feature = "fake")]
mod fake_run;
#[cfg(feature = "fake")]
mod fake_seat;
#[cfg(feature = "fake")]
mod fake_server;
#[cfg(feature = "fake")]
mod fake_values;
#[cfg(feature = "conformance")]
mod fixture;
#[cfg(feature = "conformance")]
mod fixture_values;
mod kind_names;
mod kind_objects;
#[cfg(feature = "conformance")]
mod narrow_case;
mod param_field;
mod param_source;
#[cfg(feature = "conformance")]
mod people_only_case;
mod rules_json;
mod sets;
mod sheet;
#[cfg(feature = "conformance")]
mod tree_case;
#[cfg(feature = "conformance")]
mod value_kind_fake;

pub use catalog::{
    ActivityWord, AiAccess, CallText, CallerLimit, CatalogAbsent, CatalogBlob, CatalogChoice,
    CatalogCommand, CatalogField, CatalogGrant, CatalogKind, CatalogParam, CatalogProblem,
    CatalogRule, CatalogSet, CatalogVersion, CatalogWordFact, CheckerMissing, ChoiceWord,
    DefaultValue, FormRef, HelpRef, LimitCount, MarkerLine, ModuleCatalog, NotAWord, OwnerNeed,
    ParamPath, Projection, ProjectionKind, Projections, ScopeWord, SecretMark, SeesDecl, SeesKind,
    SeesLimits, SeesSource, SetName, StampScope, StampSource, TextName, ValueKindGraph,
};
#[cfg(feature = "conformance")]
pub use condition_kit::check_leaf_maker;
#[cfg(feature = "conformance")]
pub use conformance::value_checks::ValueCheck;
pub use declaration::{declaration, declaration_within};
pub use declared::{Access, Choice, CommandKind, DeclaredCommand, Param, ParamKind};
pub use expect::Expect;
#[cfg(feature = "fake")]
pub use fake::{FakeRefusal, FakeSource, IMAGE, Mode};
#[cfg(feature = "fake")]
pub use fake_core::FakeCore;
#[cfg(feature = "fake")]
pub use fake_fixture::FakeFixture;
#[cfg(feature = "fake")]
pub use fake_rules::FakeRules;
#[cfg(feature = "conformance")]
pub use fixture::{FilterCase, FormSourceFixture};
#[cfg(feature = "conformance")]
pub use fixture_values::{BlobSample, DeclaredForm, LaneCase, Ordered, Sample, ValueField, Verify};
pub use kind_names::check_kind_names;
pub use kind_objects::check_kind_objects;
#[cfg(feature = "conformance")]
pub use narrow_case::NarrowCase;
pub use param_field::{UnsaidField, check_param_fields};
pub use param_source::ParamSource;
#[cfg(feature = "conformance")]
pub use people_only_case::PeopleOnlyCase;
pub use rules_json::DeclaredRule;
pub use sets::{Absent, DeclaredKind, JoinedSet, SetFault, check_sets};
pub use sheet::{
    ContractName, HostNeed, KindLabel, ModuleName, ModuleNeed, OldKey, ParentPin, ResolvedKind,
    RightsName, SHEET_BYTES_MAX, SHEET_COMMANDS_MAX, SHEET_DEPTH_MAX, SHEET_EXTENDS_MAX,
    SHEET_FIELDS_MAX, SHEET_KINDS_MAX, Sheet, SheetKind, SheetProblem, read_sheet, read_sheet_with,
};
#[cfg(feature = "conformance")]
pub use tree_case::TreeCase;
#[cfg(feature = "conformance")]
pub use value_kind_fake::FakeValueKindGraph;
