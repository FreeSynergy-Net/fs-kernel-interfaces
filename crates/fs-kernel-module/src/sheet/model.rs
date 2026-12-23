//! The typed value a `commands.toml` is read into.
//!
//! Pattern: Value Object (the sheet is read ONCE into these; everything else asks the object, nothing reads TOML keys again).

use super::names::{ContractName, HostNeed, KindLabel, ModuleName, RightsName};
use crate::declared::DeclaredCommand;
use crate::sets::DeclaredKind;
use fs_kernel_catalogs::software::Version;
use fs_kernel_interfaces::object::{CommandKey, KindName};
use fs_kernel_interfaces::vault::EntryKind;
use fs_kernel_signing::Digest;
use fs_kernel_types::{CommandWord, FieldDescription, StandardName};

/// One `[[parents]]` row: the module that owns a parent kind, the exact version of its published catalog and the digest of it. Build time only.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ParentPin {
    /// The module that owns the parent kinds.
    pub module: ModuleName,
    /// The exact version of its published catalog.
    pub version: Version,
    /// The digest of that catalog.
    pub digest: Digest,
}

/// One `requires` row: a module this module needs (or only recommends).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ModuleNeed {
    /// The module's host name (`person`).
    pub module: ModuleName,
    /// `true` = needed, `false` = recommended.
    pub required: bool,
    /// The oldest version of it that is enough (`x.y.z`).
    pub at_least: Option<Version>,
}

/// An old command key of a joined word: the function `word` it was served for and the old `key` (deprecated by being listed).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct OldKey {
    /// The function word.
    pub word: CommandWord,
    /// The old key.
    pub key: CommandKey,
}

/// What `extends` and `field` of a kind resolve to: the kind with its parents' fields included.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct ResolvedKind {
    /// The standard the kind follows (the row's own, else the module's `contract`).
    pub standard: StandardName,
    /// The label of the kind (the row's own, else the lower-cased `object`).
    pub label: KindLabel,
    /// The parents, in listed order.
    pub extends: Vec<KindName>,
    /// Every field: the inherited ones first, then the own ones, as the resolver of fs-kernel-types orders them.
    pub fields: Vec<FieldDescription>,
}

/// One `[[kinds]]` row, read.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct SheetKind {
    /// What the host reads of a kind: key, sets, absent, names, object, owned (inherited through `extends` too), rules.
    pub declared: DeclaredKind,
    /// The old command keys of its words.
    pub old_keys: Vec<OldKey>,
    /// `Some` when the row says `extends` or `field`; a kind without both is not resolved.
    pub resolved: Option<ResolvedKind>,
}

/// A whole `commands.toml`, read and checked.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Sheet {
    /// The module's name.
    pub module: ModuleName,
    /// The contract it serves (`module_v1`) and the version of it the sheet was written for.
    pub contract: ContractName,
    /// See `contract`.
    pub contract_version: Version,
    /// The commands (their kind is [`crate::CommandKind::default`]: the sheet does not say on what a command works).
    pub commands: Vec<DeclaredCommand>,
    /// The kinds.
    pub kinds: Vec<SheetKind>,
    /// The pinned parent catalogs (never part of an installed catalog).
    pub parents: Vec<ParentPin>,
    /// The modules this module needs.
    pub requires: Vec<ModuleNeed>,
    /// `form_source_level`: the level of the form source it serves (whole number from 1).
    pub form_source_level: Option<u32>,
    /// `host`: the oldest object host that serves a sheet-only module (`>= x.y`).
    pub host: Option<HostNeed>,
    /// `rights`: the NAME of the rights rule of the whole package.
    pub rights: Option<RightsName>,
    /// `owner = "optional"`: the service may run without an owner.
    pub owner_optional: bool,
    /// The entry kinds of `[vault] runs_with`.
    pub runs_with: Vec<EntryKind>,
}

impl Sheet {
    /// The declared kinds as the host reads them, in the order of the file.
    #[must_use]
    pub fn declared_kinds(&self) -> Vec<DeclaredKind> {
        self.kinds.iter().map(|k| k.declared.clone()).collect()
    }
}
