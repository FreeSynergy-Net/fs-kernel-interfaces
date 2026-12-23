//! One parameter of a command in a catalog (`commands[].params[]`), its choices and its preset answers.
//!
//! Pattern: Value Object (parse once at the edge); the dialog words are NAMES of text objects, never the text.

use super::parse::{Obj, number, put, put_if, put_list, put_text};
use super::problem::CatalogProblem;
use super::words::{ParamPath, TextName};
use crate::declared::ParamKind;
use crate::param_source::ParamSource;
use fs_kernel_interfaces::object::CheckedName;
use fs_kernel_types::PartName;
use serde_json::{Map, Number, Value};

/// One answer of a choice parameter: the value that goes to the command and the NAME of the text object of its label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogChoice {
    /// The text that goes to the command (may be empty: "none").
    pub value: String,
    /// The NAME of the text object the dialog shows.
    pub label: TextName,
}

/// A preset answer: a text, a number or a flag, as the file wrote it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefaultValue {
    /// A text.
    Text(String),
    /// A number as written.
    Number(Number),
    /// A flag.
    Flag(bool),
}

impl DefaultValue {
    fn read(value: &Value) -> Option<Self> {
        match value {
            Value::String(s) => Some(Self::Text(s.clone())),
            Value::Number(n) => Some(Self::Number(n.clone())),
            Value::Bool(b) => Some(Self::Flag(*b)),
            _ => None,
        }
    }

    /// The value as the text that goes to the command.
    #[must_use]
    pub fn as_text(&self) -> String {
        match self {
            Self::Text(s) => s.clone(),
            Self::Number(n) => n.to_string(),
            Self::Flag(b) => b.to_string(),
        }
    }

    fn to_value(&self) -> Value {
        match self {
            Self::Text(s) => Value::String(s.clone()),
            Self::Number(n) => Value::Number(n.clone()),
            Self::Flag(b) => Value::Bool(*b),
        }
    }
}

/// One parameter of a command.
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogParam {
    /// The path of the field (`path`).
    pub path: ParamPath,
    /// The art the dialog draws (`type`); an art this reader does not know is kept as [`ParamKind::Other`].
    pub kind: Option<ParamKind>,
    /// Must be given.
    pub required: bool,
    /// The lowest value (or length).
    pub min: Option<f64>,
    /// The highest value (or length).
    pub max: Option<f64>,
    /// The place in the dialog.
    pub order: Option<f64>,
    /// The answers to pick from.
    pub choices: Vec<CatalogChoice>,
    /// The NAME of the group title.
    pub group: Option<TextName>,
    /// The NAME of the field's label.
    pub label: Option<TextName>,
    /// The NAME of the field's hint.
    pub hint: Option<TextName>,
    /// The preset answers.
    pub default: Vec<DefaultValue>,
    /// The field takes several values.
    pub repeats: bool,
    /// The scope the host fills the value from.
    pub context: Option<ParamPath>,
    /// Where the answers come from.
    pub source: Option<ParamSource>,
    /// The parameter that carries the kind of the object this one names.
    pub sees: Option<ParamPath>,
    /// The type field of the command's kind this parameter sets.
    pub field: Option<PartName>,
}

impl CatalogParam {
    /// A parameter with a path; optional, nothing else said.
    #[must_use]
    pub fn new(path: ParamPath) -> Self {
        Self {
            path,
            kind: None,
            required: false,
            min: None,
            max: None,
            order: None,
            choices: Vec::new(),
            group: None,
            label: None,
            hint: None,
            default: Vec::new(),
            repeats: false,
            context: None,
            source: None,
            sees: None,
            field: None,
        }
    }

    pub(crate) fn read(value: &Value, path: &str) -> Result<Self, CatalogProblem> {
        let mut o = Obj::of(value, path)?;
        let mut p = Self::new(o.need_word("path", |t| ParamPath::parse(t).ok())?);
        p.kind = o.word("type", |t| (!t.is_empty()).then(|| ParamKind::from_word(t)))?;
        p.required = o.flag("required")?;
        p.min = o.number("min")?;
        p.max = o.number("max")?;
        p.order = o.number("order")?;
        p.choices = o.rows("choices", read_choice)?;
        p.group = o.word("group", |t| TextName::parse(t).ok())?;
        p.label = o.word("label", |t| TextName::parse(t).ok())?;
        p.hint = o.word("hint", |t| TextName::parse(t).ok())?;
        p.default = read_default(&mut o)?;
        p.repeats = o.flag("repeats")?;
        p.context = o.word("context", |t| ParamPath::parse(t).ok())?;
        p.source = read_source(&mut o)?;
        p.sees = o.word("sees", |t| ParamPath::parse(t).ok())?;
        p.field = o.word("field", |t| PartName::parse(t).ok())?;
        o.finish()?;
        Ok(p)
    }

    pub(crate) fn to_value(&self) -> Value {
        let mut m = Map::new();
        put(&mut m, "path", self.path.as_str());
        put_text(&mut m, "type", self.kind.as_ref().map(kind_word));
        put_if(&mut m, "required", self.required);
        for (key, n) in [("min", self.min), ("max", self.max), ("order", self.order)] {
            if let Some(n) = n {
                put(&mut m, key, number(n));
            }
        }
        put_list(
            &mut m,
            "choices",
            self.choices.iter().map(choice_value).collect(),
        );
        for (key, text) in [
            ("group", &self.group),
            ("label", &self.label),
            ("hint", &self.hint),
        ] {
            put_text(&mut m, key, text.as_ref().map(TextName::as_str));
        }
        put_list(
            &mut m,
            "default",
            self.default.iter().map(DefaultValue::to_value).collect(),
        );
        put_if(&mut m, "repeats", self.repeats);
        put_text(
            &mut m,
            "context",
            self.context.as_ref().map(ParamPath::as_str),
        );
        if let Some(s) = &self.source {
            put(
                &mut m,
                "source",
                serde_json::json!({ "form": s.form, "scope": s.scope }),
            );
        }
        put_text(&mut m, "sees", self.sees.as_ref().map(ParamPath::as_str));
        put_text(
            &mut m,
            "field",
            self.field.as_ref().map(CheckedName::as_str),
        );
        Value::Object(m)
    }
}

fn kind_word(kind: &ParamKind) -> &str {
    match kind {
        ParamKind::Art(art) => art.name(),
        ParamKind::Other(word) => word,
    }
}

fn read_choice(value: &Value, path: &str) -> Result<CatalogChoice, CatalogProblem> {
    let mut o = Obj::of(value, path)?;
    let choice = CatalogChoice {
        value: o.need_text("value")?.to_owned(),
        label: o.need_word("label", |t| TextName::parse(t).ok())?,
    };
    o.finish()?;
    Ok(choice)
}

fn choice_value(c: &CatalogChoice) -> Value {
    serde_json::json!({ "value": c.value, "label": c.label.as_str() })
}

/// `default`: one text, number or flag, or a list of them.
fn read_default(o: &mut Obj<'_>) -> Result<Vec<DefaultValue>, CatalogProblem> {
    match o.take("default") {
        None => Ok(Vec::new()),
        Some(Value::Array(list)) => list
            .iter()
            .map(|v| DefaultValue::read(v).ok_or_else(|| o.bad("default")))
            .collect(),
        Some(v) => DefaultValue::read(v)
            .map(|d| vec![d])
            .ok_or_else(|| o.bad("default")),
    }
}

/// `source`: `{ "form", "scope" }`; the template must be well formed.
fn read_source(o: &mut Obj<'_>) -> Result<Option<ParamSource>, CatalogProblem> {
    let Some(value) = o.take("source") else {
        return Ok(None);
    };
    let path = o.at("source");
    let mut s = Obj::of(value, &path)?;
    let source = ParamSource::new(s.need_text("form")?, s.text("scope")?.unwrap_or_default());
    s.finish()?;
    if source.is_valid() {
        Ok(Some(source))
    } else {
        Err(o.bad("source"))
    }
}
