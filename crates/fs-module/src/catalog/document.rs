//! Reading and writing the whole document: [`ModuleCatalog::parse`] and [`ModuleCatalog::to_json`].
//!
//! Pattern: Parse, don't validate (one strict pass; `catalog_version` is read FIRST, so a shape this reader does not know is refused as such and never as a pile of unknown keys).

use super::ModuleCatalog;
use super::command::CatalogCommand;
use super::grants::{FieldFact, check_grants};
use super::kind::CatalogKind;
use super::limits::SeesLimits;
use super::parse::{Obj, put, put_list, put_text};
use super::problem::CatalogProblem;
use super::projections::Projections;
use super::top_rows::{OwnerNeed, need_value, parent_value, read_need, read_parent};
use super::version::CatalogVersion;
use super::words::{MarkerLine, ScopeWord};
use crate::sheet::{ContractName, HostNeed, ModuleName, RightsName, plain_version};
use fs_kernel_interfaces::object::CheckedName;
use fs_kernel_interfaces::vault::EntryKind;
use serde_json::{Map, Value};

impl ModuleCatalog {
    /// Reads the text of a `catalog/commands.json` once, strictly.
    ///
    /// # Errors
    /// [`CatalogProblem`]: the text is no JSON, a required key is missing, a key is unknown at ANY level, a value has the wrong type or is
    /// no word of its kind, `catalog_version` is not one this reader knows, a command sets both caller limits, a forms reference is bad, or a
    /// help is the old inline help. The refusal holds codes and the path of the field, never a value.
    pub fn parse(text: &str) -> Result<Self, CatalogProblem> {
        let root: Value =
            serde_json::from_str(text).map_err(|_| CatalogProblem::new("catalog-not-json", ""))?;
        Self::from_value(&root)
    }

    /// As [`ModuleCatalog::parse`], for a document already parsed.
    ///
    /// # Errors
    /// As [`ModuleCatalog::parse`], except `catalog-not-json`.
    pub fn from_value(root: &Value) -> Result<Self, CatalogProblem> {
        let mut o = Obj::of(root, "")?;
        let catalog_version =
            CatalogVersion::read(o.need_text("catalog_version")?, "catalog_version")?;
        let generated = o.word("generated", |t| MarkerLine::parse(t).ok())?;
        let version = o.word("version", plain_version)?;
        let module = o.need_word("module", |t| ModuleName::parse(t).ok())?;
        let contract = o.need_word("contract", |t| ContractName::parse(t).ok())?;
        let contract_version = o.need_word("contract_version", plain_version)?;
        let mut c = Self::new(module, contract, contract_version);
        c.catalog_version = catalog_version;
        c.generated = generated;
        c.version = version;
        c.scope = o.word("scope", |t| ScopeWord::parse(t).ok())?;
        c.form_source_level = match o.take("form_source_level") {
            None => None,
            Some(v) => Some(
                v.as_u64()
                    .and_then(|n| u32::try_from(n).ok())
                    .filter(|n| *n >= 1)
                    .ok_or_else(|| o.bad("form_source_level"))?,
            ),
        };
        c.host = o.word("host", HostNeed::parse)?;
        c.requires = o.rows("requires", read_need)?;
        c.provides = o.words("provides", |t| ScopeWord::parse(t).ok())?;
        c.owner = o.word("owner", OwnerNeed::from_word)?;
        c.rights = o.word("rights", |t| RightsName::parse(t).ok())?;
        c.vault = read_vault(&mut o)?;
        c.parents = o.rows("parents", read_parent)?;
        if let Some(p) = o.take("projections") {
            c.projections = Some(Projections::read(p, &o.at("projections"))?);
        }
        if let Some(l) = o.take("sees_limits") {
            c.sees_limits = Some(SeesLimits::read(l, &o.at("sees_limits"))?);
        }
        o.need("commands")?;
        c.commands = o.rows("commands", CatalogCommand::read)?;
        c.kinds = o.rows("kinds", CatalogKind::read)?;
        o.finish()?;
        check_grants(&c.commands, |object| {
            let kind = c
                .kinds
                .iter()
                .find(|k| k.object.as_ref().is_some_and(|o| o.as_str() == object))?;
            Some(
                kind.fields
                    .iter()
                    .map(|f| FieldFact {
                        name: f.name.as_str(),
                        basic: f.basic,
                        target: f.target.as_ref().map_or("", |t| t.as_str()),
                    })
                    .collect(),
            )
        })?;
        Ok(c)
    }

    /// The catalog as JSON, written with the words the reader takes (`parse(to_json())` gives the same catalog).
    #[must_use]
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        put(&mut m, "catalog_version", self.catalog_version.to_string());
        put_text(
            &mut m,
            "generated",
            self.generated.as_ref().map(MarkerLine::as_str),
        );
        put_text(
            &mut m,
            "version",
            self.version.as_ref().map(ToString::to_string).as_deref(),
        );
        put(&mut m, "module", self.module.as_str());
        put(&mut m, "contract", self.contract.as_str());
        put(
            &mut m,
            "contract_version",
            self.contract_version.to_string(),
        );
        put_text(&mut m, "scope", self.scope.as_ref().map(ScopeWord::as_str));
        if let Some(level) = self.form_source_level {
            put(&mut m, "form_source_level", level);
        }
        put_text(&mut m, "host", self.host.map(|h| h.to_string()).as_deref());
        put_list(
            &mut m,
            "requires",
            self.requires.iter().map(need_value).collect(),
        );
        put_list(
            &mut m,
            "provides",
            self.provides
                .iter()
                .map(|p| Value::from(p.as_str()))
                .collect(),
        );
        put_text(&mut m, "owner", self.owner.map(OwnerNeed::word));
        put_text(
            &mut m,
            "rights",
            self.rights.as_ref().map(RightsName::as_str),
        );
        if !self.vault.is_empty() {
            let kinds: Vec<&str> = self.vault.iter().map(CheckedName::as_str).collect();
            put(&mut m, "vault", serde_json::json!({ "runs_with": kinds }));
        }
        put_list(
            &mut m,
            "parents",
            self.parents.iter().map(parent_value).collect(),
        );
        if let Some(p) = &self.projections {
            put(&mut m, "projections", p.to_value());
        }
        if let Some(l) = self.sees_limits {
            put(&mut m, "sees_limits", l.to_value());
        }
        put(
            &mut m,
            "commands",
            self.commands
                .iter()
                .map(CatalogCommand::to_value)
                .collect::<Vec<_>>(),
        );
        put_list(
            &mut m,
            "kinds",
            self.kinds.iter().map(CatalogKind::to_value).collect(),
        );
        Value::Object(m)
    }

    /// The catalog as the text of a `catalog/commands.json` (pretty, sorted keys).
    ///
    /// # Panics
    /// Never: a JSON value always serialises.
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(&self.to_value()).expect("a JSON value serialises")
    }
}

/// `vault`: `{ "runs_with": [entry kind, ...] }`, each kind once.
fn read_vault(o: &mut Obj<'_>) -> Result<Vec<EntryKind>, CatalogProblem> {
    let Some(value) = o.take("vault") else {
        return Ok(Vec::new());
    };
    let path = o.at("vault");
    let mut v = Obj::of(value, &path)?;
    let kinds = v.words("runs_with", |t| EntryKind::parse(t).ok())?;
    v.finish()?;
    if kinds
        .iter()
        .enumerate()
        .any(|(i, k)| kinds[..i].contains(k))
    {
        return Err(CatalogProblem::new(
            "catalog-bad-value",
            format!("{path}.runs_with"),
        ));
    }
    Ok(kinds)
}
