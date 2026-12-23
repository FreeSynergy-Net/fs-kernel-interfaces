//! The help of a command in a catalog: a text NAME, never the text.
//!
//! Pattern: Value Object (define once, refer everywhere: the help text lives once in the texts of the module; the catalog points at it).
//! The old inline help (`help.text` as a map of languages) is refused with `catalog-old-inline-help`, with no fallback.

use super::parse::{Obj, put, put_text};
use super::problem::CatalogProblem;
use super::words::TextName;
use serde_json::{Map, Value};

/// The help of one command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HelpRef {
    /// The NAME of the help text object.
    pub text: TextName,
    /// The NAME of the help topic (`person-me-create`).
    pub topic: Option<TextName>,
}

impl HelpRef {
    pub(crate) fn read(value: &Value, path: &str) -> Result<Self, CatalogProblem> {
        let mut o = Obj::of(value, path)?;
        if o.take("text").is_some_and(Value::is_object) {
            return Err(CatalogProblem::new("catalog-old-inline-help", o.at("text")));
        }
        let text = o.need_word("text", |t| TextName::parse(t).ok())?;
        let topic = o.word("topic", |t| TextName::parse(t).ok())?;
        o.finish()?;
        Ok(Self { text, topic })
    }

    pub(crate) fn to_value(&self) -> Value {
        let mut m = Map::new();
        put(&mut m, "text", self.text.as_str());
        put_text(&mut m, "topic", self.topic.as_ref().map(TextName::as_str));
        Value::Object(m)
    }
}
