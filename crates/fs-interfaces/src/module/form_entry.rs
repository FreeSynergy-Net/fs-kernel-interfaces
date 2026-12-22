//! `FormEntry`: one element of a module's `catalog/forms.json`, as a module hands it to the host with [`ModuleRead::forms`](super::ModuleRead::forms).
//!
//! Pattern: Value Object (parse once at the edge, [`RawFormEntry`] -> [`FormEntry`]) - a sheet module has no `forms.json` of its own; the host
//! derives these entries and the starter reads them where it would read the file. Nothing here decides which form a module serves.
//! Deviation: only the channels `items`, `label` and `columns` of `map` are carried (the ones a sheet module can derive); another
//! channel of a hand-written `forms.json` stays in the file.

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;
use semver::Version;

use super::TargetType;
use crate::forms::parse_version;

/// The longest word of a form, a field or a channel, in bytes.
pub const FORM_WORD_MAX: usize = 64;

/// Pattern: Value Object - a name in a `forms.json` entry (form `rows`, field `percentComplete`, channel value `publisher-key`):
/// a letter, then letters, digits and `-`, at most [`FORM_WORD_MAX`] bytes. Compared exactly.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FormWord(String);

impl CheckedName for FormWord {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(TypeProblem::Empty);
        };
        if text.len() > FORM_WORD_MAX {
            return Err(TypeProblem::TooLong);
        }
        let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'-';
        if !first.is_ascii_alphabetic() || !text.bytes().all(plain) {
            return Err(TypeProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for FormWord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Value Object - the basic type of a field as `forms.json` says it (`fields`: `text`, `number`, `date-time` ...), the same words as
/// the basic types of the form binding. An unknown word is refused, never kept as "unknown".
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum FieldBasic {
    /// `text`.
    Text,
    /// `email`.
    Email,
    /// `phone`.
    Phone,
    /// `number`.
    Number,
    /// `bool`.
    Bool,
    /// `date`.
    Date,
    /// `date-time`.
    DateTime,
    /// `choice`.
    Choice,
    /// `reference`.
    Reference,
    /// `keywords`.
    Keywords,
    /// `link`.
    Link,
    /// `image`.
    Image,
}

impl FieldBasic {
    const ALL: [Self; 12] = [
        Self::Text,
        Self::Email,
        Self::Phone,
        Self::Number,
        Self::Bool,
        Self::Date,
        Self::DateTime,
        Self::Choice,
        Self::Reference,
        Self::Keywords,
        Self::Link,
        Self::Image,
    ];

    /// The word of `forms.json`.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Email => "email",
            Self::Phone => "phone",
            Self::Number => "number",
            Self::Bool => "bool",
            Self::Date => "date",
            Self::DateTime => "date-time",
            Self::Choice => "choice",
            Self::Reference => "reference",
            Self::Keywords => "keywords",
            Self::Link => "link",
            Self::Image => "image",
        }
    }

    /// The basic type of a word; `None` for every other word (`unknown` too).
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|b| b.word() == word)
    }
}

/// Why a [`RawFormEntry`] is no [`FormEntry`]: a fixed `code` and the word it is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormEntryProblem {
    /// What is wrong (`form-entry-bad-name`, `-bad-version`, `-bad-type`, `-bad-field-name`, `-unknown-field-word`, `-bad-map`).
    pub code: &'static str,
    /// The word that was refused (as written).
    pub about: String,
}

impl FormEntryProblem {
    fn new(code: &'static str, about: &str) -> Self {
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
    /// Field name and basic word, in order.
    pub fields: Vec<(String, String)>,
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
    fields: Vec<(FormWord, FieldBasic)>,
    map: Option<FormMap>,
}

impl FormEntry {
    /// Checks `raw` once.
    ///
    /// # Errors
    /// [`FormEntryProblem`]: an empty or bad name, a version that is not `x.y.z`, an empty `type`, a bad field name, a field word that
    /// is no basic word, a field name twice, or a map whose `items`, `label` or column is bad or names no field of the entry.
    pub fn parse(raw: &RawFormEntry) -> Result<Self, FormEntryProblem> {
        let name = FormWord::parse(&raw.name)
            .map_err(|_| FormEntryProblem::new("form-entry-bad-name", &raw.name))?;
        let version = parse_version(&raw.version)
            .ok_or_else(|| FormEntryProblem::new("form-entry-bad-version", &raw.version))?;
        let type_word = TargetType::parse(&raw.type_word)
            .ok_or_else(|| FormEntryProblem::new("form-entry-bad-type", &raw.type_word))?;
        let mut fields = Vec::with_capacity(raw.fields.len());
        for (field, word) in &raw.fields {
            let field_name = FormWord::parse(field)
                .map_err(|_| FormEntryProblem::new("form-entry-bad-field-name", field))?;
            let basic = FieldBasic::from_word(word)
                .ok_or_else(|| FormEntryProblem::new("form-entry-unknown-field-word", word))?;
            if fields.iter().any(|(seen, _)| *seen == field_name) {
                return Err(FormEntryProblem::new("form-entry-duplicate-field", field));
            }
            fields.push((field_name, basic));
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
                .map(|(n, b)| (n.to_string(), b.word().to_owned()))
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

    /// The fields and their basic types, in order.
    #[must_use]
    pub fn fields(&self) -> &[(FormWord, FieldBasic)] {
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
