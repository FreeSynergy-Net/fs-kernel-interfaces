//! The typed document itself: [`ModuleCatalog`], its fields and the constructor.
//!
//! Pattern: Value Object (see the module `catalog`; reading is in `document.rs`, the declared values in `declare.rs`).

use super::{
    CatalogCommand, CatalogKind, CatalogVersion, MarkerLine, OwnerNeed, Projections, ScopeWord,
    SeesLimits,
};
use crate::sheet::{ContractName, HostNeed, ModuleName, ModuleNeed, ParentPin, RightsName};
use fs_kernel_catalogs::software::Version;
use fs_kernel_interfaces::vault::EntryKind;

/// A whole `catalog/commands.json`, read and checked.
#[derive(Clone, Debug, PartialEq)]
pub struct ModuleCatalog {
    /// The version of the catalog shape (`catalog_version`).
    pub catalog_version: CatalogVersion,
    /// The marker line of a generated file (`generated`).
    pub generated: Option<MarkerLine>,
    /// The module's own version (`version`); the starter shows the contract version when it is missing.
    pub version: Option<Version>,
    /// The module's host name.
    pub module: ModuleName,
    /// The contract it serves (`module_v1`).
    pub contract: ContractName,
    /// The version of the contract it was written for.
    pub contract_version: Version,
    /// The scope (`own-contract`).
    pub scope: Option<ScopeWord>,
    /// The level of the form source it serves (a whole number from 1).
    pub form_source_level: Option<u32>,
    /// The oldest object host that serves a sheet-only module.
    pub host: Option<HostNeed>,
    /// The modules it needs or recommends.
    pub requires: Vec<ModuleNeed>,
    /// What it provides (`tasks`).
    pub provides: Vec<ScopeWord>,
    /// `optional`: the service may run without an owner.
    pub owner: Option<OwnerNeed>,
    /// The NAME of the rights rule of the whole package.
    pub rights: Option<RightsName>,
    /// The entry kinds of `vault.runs_with`.
    pub vault: Vec<EntryKind>,
    /// The pinned parent catalogs (build time; the writer leaves them out of an installed file).
    pub parents: Vec<ParentPin>,
    /// The named shapes a native word may read.
    pub projections: Option<Projections>,
    /// The bounds of a `sees` decision (`hops`, `scan`).
    pub sees_limits: Option<SeesLimits>,
    /// The commands; `[]` is valid (a sheet-only module).
    pub commands: Vec<CatalogCommand>,
    /// The kinds.
    pub kinds: Vec<CatalogKind>,
}

impl ModuleCatalog {
    /// A catalog of the newest shape with the three required header words and no commands, no kinds.
    #[must_use]
    pub fn new(module: ModuleName, contract: ContractName, contract_version: Version) -> Self {
        Self {
            catalog_version: CatalogVersion::current(),
            generated: None,
            version: None,
            module,
            contract,
            contract_version,
            scope: None,
            form_source_level: None,
            host: None,
            requires: Vec::new(),
            provides: Vec::new(),
            owner: None,
            rights: None,
            vault: Vec::new(),
            parents: Vec::new(),
            projections: None,
            sees_limits: None,
            commands: Vec::new(),
            kinds: Vec::new(),
        }
    }
}
