//! One field of a kind in a catalog (`kinds[].fields[]`): the words of `FieldDescription` of fs-kernel-types.
//!
//! Pattern: Value Object (parse once at the edge). The basic type is the SHEET word, `BasicType` of fs-kernel-types (`dateTime`,
//! `integer`, `multilineText`, `objectId`, `measure`, `duration`, `language`, `mediaType`, `key`, `line`, `prose` ...), kept as that
//! checked key object: `FieldBasic` of `forms.json` (fs-kernel-interfaces) spells another list for another file, and a second list here
//! would let the two drift.

use super::parse::{Obj, put, put_if, put_text};
use super::problem::CatalogProblem;
use super::words::{ChoiceWord, LimitCount, SecretMark, TextName};
use fs_kernel_interfaces::object::{CheckedName, KindName};
use fs_kernel_types::{BasicType, DimensionName, PartName};
use serde_json::{Map, Value};

/// One own or inherited field of a kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogField {
    /// The field name (`estimatedDuration`).
    pub name: PartName,
    /// The basic type.
    pub basic: BasicType,
    /// The NAME of the text object that labels the field.
    pub label: TextName,
    /// Must be given.
    pub required: bool,
    /// Holds several values.
    pub multiple: bool,
    /// The kind a `reference` points at.
    pub target: Option<KindName>,
    /// The keys of a `choice`.
    pub choices: Vec<ChoiceWord>,
    /// The module alone writes it.
    pub read_only: bool,
    /// For a `measure`: the dimension its unit belongs to.
    pub dimension: Option<DimensionName>,
    /// The ceiling of an owned part list (`max_parts`); the host holds a floor no catalog lifts.
    pub max_parts: Option<LimitCount>,
    /// The most languages one text value holds (`max_languages`, for `line` and `prose`); the host clamps it under its floor.
    pub max_languages: Option<LimitCount>,
    /// The most bytes of one language of a text value (`max_value_bytes`).
    pub max_value_bytes: Option<LimitCount>,
    /// The most bytes of the whole map of a text value (`max_total_bytes`).
    pub max_total_bytes: Option<LimitCount>,
    /// The field is secret (`"secret": true`): a floor, never indexed or listed by the host.
    pub secret: Option<SecretMark>,
    /// The value kind the field is an instance of (`of`); private, read with [`CatalogField::of`], set with [`CatalogField::with_of`].
    of: Option<KindName>,
}

impl CatalogField {
    /// A field of `basic` type, optional, single, editable.
    #[must_use]
    pub fn new(name: PartName, basic: BasicType, label: TextName) -> Self {
        Self {
            name,
            basic,
            label,
            required: false,
            multiple: false,
            target: None,
            choices: Vec::new(),
            read_only: false,
            dimension: None,
            max_parts: None,
            max_languages: None,
            max_value_bytes: None,
            max_total_bytes: None,
            secret: None,
            of: None,
        }
    }

    /// The value kind of the kind graph the field is an instance of (`of = "email-address"`), `None` = the basic type alone.
    ///
    /// `of` only NARROWS: the basic type of the field and the basic type of the kind must fit, and the checker of the kind runs IN ADDITION
    /// to the check of the basic type, never instead of it. A catalog with an `of` is checked by [`ModuleCatalog::check_value_kinds`](super::ModuleCatalog::check_value_kinds).
    #[must_use]
    pub fn of(&self) -> Option<&KindName> {
        self.of.as_ref()
    }

    /// The field, as an instance of the value kind `kind` (see [`CatalogField::of`]).
    #[must_use]
    pub fn with_of(mut self, kind: KindName) -> Self {
        self.of = Some(kind);
        self
    }

    pub(crate) fn read(value: &Value, path: &str) -> Result<Self, CatalogProblem> {
        let mut o = Obj::of(value, path)?;
        let name = o.need_word("name", |t| PartName::parse(t).ok())?;
        let basic = o.need_word("basic", |t| {
            BasicType::from_word(t).filter(|b| *b != BasicType::Unknown)
        })?;
        let field = Self {
            name,
            basic,
            label: o.need_word("label", |t| TextName::parse(t).ok())?,
            required: o.flag("required")?,
            multiple: o.flag("multiple")?,
            target: o.word("target", |t| KindName::parse(t).ok())?,
            choices: o.words("choices", |t| ChoiceWord::parse(t).ok())?,
            read_only: o.flag("read_only")?,
            dimension: o.word("dimension", |t| DimensionName::parse(t).ok())?,
            max_parts: o.count("max_parts")?,
            max_languages: o.count("max_languages")?,
            max_value_bytes: o.count("max_value_bytes")?,
            max_total_bytes: o.count("max_total_bytes")?,
            secret: o.flag("secret")?.then_some(SecretMark),
            of: o.word("of", |t| KindName::parse(t).ok())?,
        };
        if field.dimension.is_some() && basic != BasicType::Measure {
            return Err(o.bad("dimension"));
        }
        o.finish()?;
        Ok(field)
    }

    pub(crate) fn to_value(&self) -> Value {
        let mut m = Map::new();
        put(&mut m, "name", self.name.as_str());
        put(&mut m, "basic", self.basic.word());
        put(&mut m, "label", self.label.as_str());
        put_if(&mut m, "required", self.required);
        put_if(&mut m, "multiple", self.multiple);
        put_text(
            &mut m,
            "target",
            self.target.as_ref().map(CheckedName::as_str),
        );
        if !self.choices.is_empty() {
            put(
                &mut m,
                "choices",
                self.choices
                    .iter()
                    .map(super::words::ChoiceWord::as_str)
                    .collect::<Vec<_>>(),
            );
        }
        put_if(&mut m, "read_only", self.read_only);
        put_text(
            &mut m,
            "dimension",
            self.dimension.as_ref().map(CheckedName::as_str),
        );
        for (key, n) in [
            ("max_parts", self.max_parts),
            ("max_languages", self.max_languages),
            ("max_value_bytes", self.max_value_bytes),
            ("max_total_bytes", self.max_total_bytes),
        ] {
            if let Some(n) = n {
                put(&mut m, key, n.get());
            }
        }
        put_if(&mut m, "secret", self.secret.is_some());
        put_text(&mut m, "of", self.of.as_ref().map(CheckedName::as_str));
        Value::Object(m)
    }
}
