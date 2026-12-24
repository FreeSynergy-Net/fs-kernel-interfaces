//! One kind in a catalog (`kinds[]`).
//!
//! Pattern: Value Object (parse once at the edge). A kind of a catalog is the RESOLVED kind: its `fields` already hold the inherited ones, `extends` names the parents.

use super::field::CatalogField;
use super::kind_rows::{
    AiAccess, CatalogAbsent, CatalogRule, CatalogSet, CatalogWordFact, FormRef, absent_value,
    fact_value, old_key_value, read_absent, read_fact, read_old_key, read_rule, read_set,
    rule_value, set_value,
};
use super::parse::{Obj, put, put_if, put_list, put_text};
use super::problem::CatalogProblem;
use super::sees::SeesDecl;
use super::stamp::{StampSource, read_stamped, stamped_value};
use crate::sheet::{KindLabel, OldKey};
use fs_kernel_interfaces::object::{CheckedName, KindKey, KindName};
use fs_kernel_types::{PartName, StandardName};
use serde_json::{Map, Value};

/// One declared kind of a module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogKind {
    /// The kind: the first part of its command keys.
    pub kind: KindKey,
    /// The name of the type description of its records.
    pub object: Option<KindName>,
    /// The type field that names a record.
    pub names: Option<PartName>,
    /// The function sets it joined.
    pub sets: Vec<CatalogSet>,
    /// What it declares away.
    pub absent: Vec<CatalogAbsent>,
    /// The parents.
    pub extends: Vec<KindName>,
    /// Every field, the inherited ones included.
    pub fields: Vec<CatalogField>,
    /// The standard the kind follows.
    pub standard: Option<StandardName>,
    /// The NAME of the label text.
    pub label: Option<KindLabel>,
    /// The record rules.
    pub rules: Vec<CatalogRule>,
    /// The old command keys of its words.
    pub old_keys: Vec<OldKey>,
    /// The tighten-only facts of its generated words.
    pub words: Vec<CatalogWordFact>,
    /// What an AI actor may do with its objects; a missing key reads `No`, and the writer always says the word.
    pub ai_access: AiAccess,
    /// The forms it delivers.
    pub forms: Vec<FormRef>,
    /// Who sees which record.
    pub sees: Option<SeesDecl>,
    /// The reference fields whose records go with their owner.
    pub owned: Vec<PartName>,
    /// The fields the host fills (`stamped`), sorted by field name, the inherited ones included once the document is read; empty = none.
    pub stamped: Vec<(PartName, StampSource)>,
    /// The records are only added, never changed or removed (`append_only`); a child kind of an append-only parent is append-only too.
    pub append_only: bool,
}

impl CatalogKind {
    /// A kind that says nothing else yet.
    #[must_use]
    pub fn new(kind: KindKey) -> Self {
        Self {
            kind,
            object: None,
            names: None,
            sets: Vec::new(),
            absent: Vec::new(),
            extends: Vec::new(),
            fields: Vec::new(),
            standard: None,
            label: None,
            rules: Vec::new(),
            old_keys: Vec::new(),
            words: Vec::new(),
            ai_access: AiAccess::No,
            forms: Vec::new(),
            sees: None,
            owned: Vec::new(),
            stamped: Vec::new(),
            append_only: false,
        }
    }

    /// The stamped fields with their sources, by field name.
    pub fn stamped(&self) -> impl Iterator<Item = (&PartName, &StampSource)> {
        self.stamped.iter().map(|(field, source)| (field, source))
    }

    /// Whether the records of the kind are append-only.
    #[must_use]
    pub fn append_only(&self) -> bool {
        self.append_only
    }

    pub(crate) fn read(value: &Value, path: &str) -> Result<Self, CatalogProblem> {
        let mut o = Obj::of(value, path)?;
        let mut k = Self::new(o.need_word("kind", |t| KindKey::parse(t).ok())?);
        k.object = o.word("object", |t| KindName::parse(t).ok())?;
        k.names = o.word("names", |t| PartName::parse(t).ok())?;
        k.sets = o.rows("sets", read_set)?;
        k.absent = o.rows("absent", read_absent)?;
        k.extends = o.words("extends", |t| KindName::parse(t).ok())?;
        k.fields = o.rows("fields", CatalogField::read)?;
        k.standard = o.word("standard", |t| StandardName::parse(t).ok())?;
        k.label = o.word("label", |t| KindLabel::parse(t).ok())?;
        k.rules = o.rows("rules", read_rule)?;
        k.old_keys = o.rows("old_keys", read_old_key)?;
        k.words = o.rows("words", read_fact)?;
        k.ai_access = o
            .word("ai_access", AiAccess::from_word)?
            .unwrap_or_default();
        k.forms = read_forms(&mut o)?;
        if let Some(sees) = o.take("sees") {
            k.sees = Some(SeesDecl::read(sees, &o.at("sees"))?);
        }
        k.owned = o.words("owned", |t| PartName::parse(t).ok())?;
        k.stamped = read_stamped(&mut o)?;
        k.append_only = o.flag("append_only")?;
        o.finish()?;
        Ok(k)
    }

    pub(crate) fn to_value(&self) -> Value {
        let mut m = Map::new();
        put(&mut m, "kind", self.kind.as_str());
        put_text(
            &mut m,
            "object",
            self.object.as_ref().map(CheckedName::as_str),
        );
        put_text(
            &mut m,
            "names",
            self.names.as_ref().map(CheckedName::as_str),
        );
        put_list(&mut m, "sets", self.sets.iter().map(set_value).collect());
        put_list(
            &mut m,
            "absent",
            self.absent.iter().map(absent_value).collect(),
        );
        put_list(
            &mut m,
            "extends",
            self.extends
                .iter()
                .map(|e| Value::from(e.as_str()))
                .collect(),
        );
        put_list(
            &mut m,
            "fields",
            self.fields.iter().map(CatalogField::to_value).collect(),
        );
        put_text(
            &mut m,
            "standard",
            self.standard.as_ref().map(CheckedName::as_str),
        );
        put_text(&mut m, "label", self.label.as_ref().map(KindLabel::as_str));
        put_list(&mut m, "rules", self.rules.iter().map(rule_value).collect());
        put_list(
            &mut m,
            "old_keys",
            self.old_keys.iter().map(old_key_value).collect(),
        );
        put_list(&mut m, "words", self.words.iter().map(fact_value).collect());
        put(&mut m, "ai_access", self.ai_access.word());
        put_list(
            &mut m,
            "forms",
            self.forms
                .iter()
                .map(|f| Value::from(f.to_string()))
                .collect(),
        );
        if let Some(s) = &self.sees {
            put(&mut m, "sees", s.to_value());
        }
        put_list(
            &mut m,
            "owned",
            self.owned.iter().map(|p| Value::from(p.as_str())).collect(),
        );
        if let Some(stamped) = stamped_value(&self.stamped) {
            put(&mut m, "stamped", stamped);
        }
        put_if(&mut m, "append_only", self.append_only);
        Value::Object(m)
    }
}

/// `forms`: `name@x.y.z` words, each name once.
pub(super) fn read_forms(o: &mut Obj<'_>) -> Result<Vec<FormRef>, CatalogProblem> {
    let list = o.list("forms")?;
    let mut forms: Vec<FormRef> = Vec::new();
    for (i, entry) in list.iter().enumerate() {
        let bad =
            || CatalogProblem::new("catalog-bad-forms-ref", format!("{}[{i}]", o.at("forms")));
        let form = entry.as_str().and_then(FormRef::parse).ok_or_else(bad)?;
        if forms.iter().any(|f| f.name == form.name) {
            return Err(bad());
        }
        forms.push(form);
    }
    Ok(forms)
}
