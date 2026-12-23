//! The ONE reader of `vault.runs_with` in an INSTALLED catalog (`catalog/commands.json`), for every caller.
//!
//! Pattern: Adapter + Null Object (the already-parsed catalog value is read into an [`AccessKind`]; every refusal is `AccessKind::none()`,
//! never a guess and never a panic). The vault service and the package check of the blueprint tool call this ONE code, so the service
//! need not depend on a tool crate (review row 3d, Q4).
//!
//! The input is a `serde_json::Value`: the catalog is JSON, and a typed tree of its own would only copy that crate. A runner is resolved
//! with the `runs_with` of ITS OWN catalog and only when its package is the module of that catalog (review VA-M5): a spec never says its
//! own `runs_with`. Fail closed means "no access", never "less": a bad entry refuses the whole list, nothing is dropped silently.

use fs_kernel_types::CheckedName;
use serde_json::Value;

use super::{AccessKind, AccessKinds, EntryKind, VaultSettings};

/// The key of the vault table in the catalog.
const KEY: &str = "vault";
/// The key of the entry kinds a module may run with.
const RUNS_WITH: &str = "runs_with";
/// The key of the module a catalog belongs to.
const MODULE: &str = "module";
/// The key of the runner access kind (the only kind that has `runs_with`).
const RUNNER: &str = "runner";

/// Pattern: Value Object - why a catalog read refused, for a caller that wants to log it. A refusal is always `AccessKind::none()` too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CatalogProblem {
    /// `vault.runs_with` is there but is not a list.
    NotAList,
    /// An entry of `runs_with` is not text.
    NotText,
    /// An entry of `runs_with` is text that is no entry kind.
    UnknownEntryKind,
    /// An entry kind stands twice in `runs_with`.
    DoubledEntryKind,
    /// The catalog names no module (missing or not text), so no runner can belong to it.
    NoModule,
    /// A runner whose package is not the module of this catalog.
    ForeignRunner,
    /// The spec itself was refused (unknown access kind, a name not of its form).
    SpecRefused,
}

impl std::fmt::Display for CatalogProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NotAList => "vault.runs_with is not a list",
            Self::NotText => "vault.runs_with has an entry that is not text",
            Self::UnknownEntryKind => "vault.runs_with names an unknown entry kind",
            Self::DoubledEntryKind => "vault.runs_with names an entry kind twice",
            Self::NoModule => "the catalog names no module",
            Self::ForeignRunner => "a runner of another module than this catalog's",
            Self::SpecRefused => "the access spec was refused",
        })
    }
}

impl std::error::Error for CatalogProblem {}

/// Pattern: Strategy - reads `vault.runs_with` and resolves a spec against a catalog. The standard reader is [`StandardCatalogReader`].
pub trait CatalogReader {
    /// The entry kinds the catalog lets its module run with; empty when it has no `vault` table or no `runs_with`.
    ///
    /// # Errors
    /// `NotAList`, `NotText`, `UnknownEntryKind`, `DoubledEntryKind`: the whole list is refused, no entry is dropped.
    fn runs_with(&self, catalog: &Value) -> Result<Vec<EntryKind>, CatalogProblem>;

    /// The access a spec names for the module of `catalog`; a runner comes back resolved with the `runs_with` of THIS catalog.
    ///
    /// # Errors
    /// `SpecRefused`, `NoModule`, `ForeignRunner`, or a problem of [`CatalogReader::runs_with`].
    fn try_access(
        &self,
        catalog: &Value,
        kind: &str,
        package: &str,
        part: &str,
    ) -> Result<AccessKind, CatalogProblem>;

    /// [`CatalogReader::try_access`], failing closed: every refusal is [`AccessKind::none`]. This is what the vault calls.
    fn access(&self, catalog: &Value, kind: &str, package: &str, part: &str) -> AccessKind {
        self.try_access(catalog, kind, package, part)
            .unwrap_or_else(|_| AccessKind::none())
    }
}

/// Pattern: Adapter - the standard reader: the access kinds registry parses the spec once, the catalog resolves a runner.
pub struct StandardCatalogReader {
    kinds: AccessKinds,
}

impl StandardCatalogReader {
    /// A reader over the standard kinds with the management package of `settings`.
    #[must_use]
    pub fn new(settings: &VaultSettings) -> Self {
        Self {
            kinds: AccessKinds::standard(settings),
        }
    }

    /// A reader over a registry of the caller's own.
    #[must_use]
    pub fn with_kinds(kinds: AccessKinds) -> Self {
        Self { kinds }
    }
}

impl CatalogReader for StandardCatalogReader {
    fn runs_with(&self, catalog: &Value) -> Result<Vec<EntryKind>, CatalogProblem> {
        let Some(list) = catalog.get(KEY).and_then(|v| v.get(RUNS_WITH)) else {
            return Ok(Vec::new());
        };
        let mut seen: Vec<EntryKind> = Vec::new();
        for entry in list.as_array().ok_or(CatalogProblem::NotAList)? {
            let word = entry.as_str().ok_or(CatalogProblem::NotText)?;
            let kind = EntryKind::parse(word).map_err(|_| CatalogProblem::UnknownEntryKind)?;
            if seen.contains(&kind) {
                return Err(CatalogProblem::DoubledEntryKind);
            }
            seen.push(kind);
        }
        Ok(seen)
    }

    fn try_access(
        &self,
        catalog: &Value,
        kind: &str,
        package: &str,
        part: &str,
    ) -> Result<AccessKind, CatalogProblem> {
        let access = self
            .kinds
            .parse_spec(kind, package, part)
            .map_err(|_| CatalogProblem::SpecRefused)?;
        if access.key() != RUNNER {
            return Ok(access);
        }
        let module = catalog
            .get(MODULE)
            .and_then(Value::as_str)
            .ok_or(CatalogProblem::NoModule)?;
        if access.package().map(CheckedName::as_str) != Some(module) {
            return Err(CatalogProblem::ForeignRunner);
        }
        Ok(access.resolved(self.runs_with(catalog)?))
    }
}
