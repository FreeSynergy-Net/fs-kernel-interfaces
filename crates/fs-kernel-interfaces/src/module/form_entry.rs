//! `FormEntry`: one element of a module's `catalog/forms.json`, as a module hands it to the host with [`ModuleRead::forms`](super::ModuleRead::forms).
//!
//! Pattern: Value Object (parse once at the edge, [`RawFormEntry`] -> [`FormEntry`]) - a sheet module has no `forms.json` of its own; the host
//! derives these entries and the starter reads them where it would read the file. Nothing here decides which form a module serves.
//! Deviation: only the channels `items`, `label` and `columns` of `map` are carried (the ones a sheet module can derive); another
//! channel of a hand-written `forms.json` stays in the file.

use fs_kernel_types::contract_name::CheckedName;
use semver::Version;

use super::TargetType;
use super::field_desc::{FieldDesc, RawField};
use super::form_word::FormWord;
use crate::forms::parse_version;

/// Why a [`RawFormEntry`] is no [`FormEntry`]: a fixed `code` and the word it is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormEntryProblem {
    /// What is wrong (`form-entry-bad-name`, `-bad-version`, `-bad-type`, `-bad-field-name`, `-unknown-field-word`, `-dimension-not-measure`, `-bad-dimension`, `-bad-map`).
    pub code: &'static str,
    /// The word that was refused (as written).
    pub about: String,
}

impl FormEntryProblem {
    pub(super) fn new(code: &'static str, about: &str) -> Self {
        Self {
            code,
            about: about.to_owned(),
        }
    }
}

/// The `map` of an entry as text, at the edge (file, derivation): `items` (the kind), `label` (a field), `columns` (fields).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawFormMap {
    /// The kind the rows are of.
    pub items: String,
    /// The field that names a row.
    pub label: String,
    /// The fields shown as columns.
    pub columns: Vec<String>,
}

/// An entry as text, at the edge: what a file or a derivation holds before [`FormEntry::parse`] checks it. Field order is kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawFormEntry {
    /// The form name (`rows`).
    pub name: String,
    /// The form version, `x.y.z`.
    pub version: String,
    /// The kind the entry serves (`type`, the `object` word of the kind).
    pub type_word: String,
    /// The fields (name, basic word, dimension), in order.
    pub fields: Vec<RawField>,
    /// The map; `None` = the entry says none.
    pub map: Option<RawFormMap>,
}

/// Pattern: Value Object - the checked `map` of an entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormMap {
    items: TargetType,
    label: FormWord,
    columns: Vec<FormWord>,
}

impl FormMap {
    /// The kind the rows are of.
    #[must_use]
    pub fn items(&self) -> &TargetType {
        &self.items
    }

    /// The field that names a row.
    #[must_use]
    pub fn label(&self) -> &FormWord {
        &self.label
    }

    /// The fields shown as columns.
    #[must_use]
    pub fn columns(&self) -> &[FormWord] {
        &self.columns
    }
}

/// Pattern: Value Object - one element of `forms.json`: name, version, kind, fields and the optional map. Built only by [`FormEntry::parse`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormEntry {
    name: FormWord,
    version: Version,
    type_word: TargetType,
    fields: Vec<(FormWord, FieldDesc)>,
    map: Option<FormMap>,
}

impl FormEntry {
    /// Checks `raw` once.
    ///
    /// # Errors
    /// [`FormEntryProblem`]: an empty or bad name, a version that is not `x.y.z`, an empty `type`, a bad field name, a field word that
    /// is no basic word, a dimension on a field that is no `measure` or that is no dimension name, a field name twice, or a map whose `items`, `label` or column is bad or names no field of the entry.
    pub fn parse(raw: &RawFormEntry) -> Result<Self, FormEntryProblem> {
        let name = FormWord::parse(&raw.name)
            .map_err(|_| FormEntryProblem::new("form-entry-bad-name", &raw.name))?;
        let version = parse_version(&raw.version)
            .ok_or_else(|| FormEntryProblem::new("form-entry-bad-version", &raw.version))?;
        let type_word = TargetType::parse(&raw.type_word)
            .ok_or_else(|| FormEntryProblem::new("form-entry-bad-type", &raw.type_word))?;
        let mut fields = Vec::with_capacity(raw.fields.len());
        for field in &raw.fields {
            let field_name = FormWord::parse(&field.name)
                .map_err(|_| FormEntryProblem::new("form-entry-bad-field-name", &field.name))?;
            let desc = FieldDesc::parse(field)?;
            if fields.iter().any(|(seen, _)| *seen == field_name) {
                return Err(FormEntryProblem::new(
                    "form-entry-duplicate-field",
                    &field.name,
                ));
            }
            fields.push((field_name, desc));
        }
        let map = raw.map.as_ref().map(parse_map).transpose()?;
        if let Some(map) = &map {
            let known = |word: &FormWord| fields.iter().any(|(name, _)| name == word);
            if let Some(unknown) = std::iter::once(&map.label)
                .chain(&map.columns)
                .find(|word| !known(word))
            {
                return Err(FormEntryProblem::new(
                    "form-entry-map-field-unknown",
                    &unknown.to_string(),
                ));
            }
        }
        Ok(Self {
            name,
            version,
            type_word,
            fields,
            map,
        })
    }

    /// The entry as text again (the reverse of [`parse`](Self::parse)).
    #[must_use]
    pub fn to_raw(&self) -> RawFormEntry {
        RawFormEntry {
            name: self.name.to_string(),
            version: self.version.to_string(),
            type_word: self.type_word.as_str().to_owned(),
            fields: self
                .fields
                .iter()
                .map(|(n, d)| d.to_raw(n.to_string()))
                .collect(),
            map: self.map.as_ref().map(|m| RawFormMap {
                items: m.items.as_str().to_owned(),
                label: m.label.to_string(),
                columns: m.columns.iter().map(ToString::to_string).collect(),
            }),
        }
    }

    /// The form name.
    #[must_use]
    pub fn name(&self) -> &FormWord {
        &self.name
    }

    /// The form version.
    #[must_use]
    pub fn version(&self) -> &Version {
        &self.version
    }

    /// The kind the entry serves.
    #[must_use]
    pub fn type_word(&self) -> &TargetType {
        &self.type_word
    }

    /// The fields and their descriptions (basic type, dimension), in order.
    #[must_use]
    pub fn fields(&self) -> &[(FormWord, FieldDesc)] {
        &self.fields
    }

    /// The map, if the entry has one.
    #[must_use]
    pub fn map(&self) -> Option<&FormMap> {
        self.map.as_ref()
    }
}

fn parse_map(raw: &RawFormMap) -> Result<FormMap, FormEntryProblem> {
    let bad = |about: &str| FormEntryProblem::new("form-entry-bad-map", about);
    let items = TargetType::parse(&raw.items).ok_or_else(|| bad(&raw.items))?;
    let label = FormWord::parse(&raw.label).map_err(|_| bad(&raw.label))?;
    let columns = raw
        .columns
        .iter()
        .map(|c| FormWord::parse(c).map_err(|_| bad(c)))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(FormMap {
        items,
        label,
        columns,
    })
}
