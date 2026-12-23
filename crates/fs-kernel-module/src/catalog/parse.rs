//! The one strict reader of a JSON object: every key it is asked for is marked, any other key refuses the whole object.
//!
//! Pattern: Parse, don't validate (one pass per object, the path of the field travels with it). No `serde(flatten)` and no tolerant
//! fallback: an unknown key is `catalog-unknown-key` at EVERY level (top, command, parameter, kind, field, form ref ...).

use super::problem::CatalogProblem;
use serde_json::{Map, Value};

/// One JSON object being read.
pub(crate) struct Obj<'a> {
    map: &'a Map<String, Value>,
    path: String,
    seen: Vec<&'static str>,
}

/// The path of the entry `index` of the list `key` under `path`.
pub(crate) fn at_index(path: &str, key: &str, index: usize) -> String {
    format!("{}[{index}]", join(path, key))
}

fn join(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_owned()
    } else {
        format!("{path}.{key}")
    }
}

impl<'a> Obj<'a> {
    /// `value` must be a JSON object.
    pub(crate) fn of(value: &'a Value, path: &str) -> Result<Self, CatalogProblem> {
        match value {
            Value::Object(map) => Ok(Self {
                map,
                path: path.to_owned(),
                seen: Vec::new(),
            }),
            _ => Err(CatalogProblem::new("catalog-not-object", path)),
        }
    }

    /// The path of `key` in this object.
    pub(crate) fn at(&self, key: &str) -> String {
        join(&self.path, key)
    }

    pub(crate) fn wrong(&self, key: &str) -> CatalogProblem {
        CatalogProblem::new("catalog-wrong-type", self.at(key))
    }

    pub(crate) fn bad(&self, key: &str) -> CatalogProblem {
        CatalogProblem::new("catalog-bad-value", self.at(key))
    }

    /// The value of `key`, marked as read; `None` = not there.
    pub(crate) fn take(&mut self, key: &'static str) -> Option<&'a Value> {
        self.seen.push(key);
        self.map.get(key)
    }

    /// As [`Obj::take`], for a key that must be there.
    pub(crate) fn need(&mut self, key: &'static str) -> Result<&'a Value, CatalogProblem> {
        self.take(key)
            .ok_or_else(|| CatalogProblem::new("catalog-missing-key", self.at(key)))
    }

    /// A text that may be missing; another type refuses.
    pub(crate) fn text(&mut self, key: &'static str) -> Result<Option<&'a str>, CatalogProblem> {
        match self.take(key) {
            None => Ok(None),
            Some(Value::String(s)) => Ok(Some(s)),
            Some(_) => Err(self.wrong(key)),
        }
    }

    pub(crate) fn need_text(&mut self, key: &'static str) -> Result<&'a str, CatalogProblem> {
        self.text(key)?
            .ok_or_else(|| CatalogProblem::new("catalog-missing-key", self.at(key)))
    }

    /// A flag that is `false` when missing; another type refuses.
    pub(crate) fn flag(&mut self, key: &'static str) -> Result<bool, CatalogProblem> {
        match self.take(key) {
            None => Ok(false),
            Some(Value::Bool(b)) => Ok(*b),
            Some(_) => Err(self.wrong(key)),
        }
    }

    /// A finite number that may be missing.
    pub(crate) fn number(&mut self, key: &'static str) -> Result<Option<f64>, CatalogProblem> {
        match self.take(key) {
            None => Ok(None),
            Some(Value::Number(n)) => n
                .as_f64()
                .filter(|f| f.is_finite())
                .map(Some)
                .ok_or_else(|| self.bad(key)),
            Some(_) => Err(self.wrong(key)),
        }
    }

    /// A count (a whole number from 1) that may be missing.
    pub(crate) fn count(
        &mut self,
        key: &'static str,
    ) -> Result<Option<super::words::LimitCount>, CatalogProblem> {
        match self.take(key) {
            None => Ok(None),
            Some(Value::Number(n)) => n
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .and_then(super::words::LimitCount::new)
                .map(Some)
                .ok_or_else(|| self.bad(key)),
            Some(_) => Err(self.wrong(key)),
        }
    }

    /// A list that is empty when missing; another type refuses.
    pub(crate) fn list(&mut self, key: &'static str) -> Result<&'a [Value], CatalogProblem> {
        match self.take(key) {
            None => Ok(&[]),
            Some(Value::Array(list)) => Ok(list),
            Some(_) => Err(self.wrong(key)),
        }
    }

    /// A checked word that may be missing: `parse` says whether the text is one.
    pub(crate) fn word<T>(
        &mut self,
        key: &'static str,
        parse: impl Fn(&str) -> Option<T>,
    ) -> Result<Option<T>, CatalogProblem> {
        self.text(key)?
            .map(|t| parse(t).ok_or_else(|| self.bad(key)))
            .transpose()
    }

    pub(crate) fn need_word<T>(
        &mut self,
        key: &'static str,
        parse: impl Fn(&str) -> Option<T>,
    ) -> Result<T, CatalogProblem> {
        let text = self.need_text(key)?;
        parse(text).ok_or_else(|| self.bad(key))
    }

    /// A list of checked words (empty when missing).
    pub(crate) fn words<T>(
        &mut self,
        key: &'static str,
        parse: impl Fn(&str) -> Option<T>,
    ) -> Result<Vec<T>, CatalogProblem> {
        let list = self.list(key)?;
        list.iter()
            .enumerate()
            .map(|(i, v)| {
                v.as_str().and_then(&parse).ok_or_else(|| {
                    CatalogProblem::new("catalog-bad-value", at_index(&self.path, key, i))
                })
            })
            .collect()
    }

    /// Reads every entry of the object list `key` with `read(entry, path)`.
    pub(crate) fn rows<T>(
        &mut self,
        key: &'static str,
        read: impl Fn(&Value, &str) -> Result<T, CatalogProblem>,
    ) -> Result<Vec<T>, CatalogProblem> {
        let list = self.list(key)?;
        list.iter()
            .enumerate()
            .map(|(i, v)| read(v, &at_index(&self.path, key, i)))
            .collect()
    }

    /// Refuses a key nobody asked for.
    pub(crate) fn finish(self) -> Result<(), CatalogProblem> {
        match self.map.keys().find(|k| !self.seen.contains(&k.as_str())) {
            Some(key) => Err(CatalogProblem::new(
                "catalog-unknown-key",
                join(&self.path, key),
            )),
            None => Ok(()),
        }
    }
}

/// Starts a JSON object for a writer.
pub(crate) fn put(map: &mut Map<String, Value>, key: &str, value: impl Into<Value>) {
    map.insert(key.to_owned(), value.into());
}

/// `put` for a flag that is written only when set (a default is not written).
pub(crate) fn put_if(map: &mut Map<String, Value>, key: &str, on: bool) {
    if on {
        map.insert(key.to_owned(), Value::Bool(true));
    }
}

/// `put` for a text that may be missing.
pub(crate) fn put_text(map: &mut Map<String, Value>, key: &str, text: Option<&str>) {
    if let Some(text) = text {
        put(map, key, text);
    }
}

/// `put` for a list that is written only when it has entries.
pub(crate) fn put_list(map: &mut Map<String, Value>, key: &str, list: Vec<Value>) {
    if !list.is_empty() {
        put(map, key, Value::Array(list));
    }
}

/// A finite number as JSON (a whole value is written whole).
pub(crate) fn number(f: f64) -> Value {
    #[allow(clippy::cast_possible_truncation, clippy::float_cmp)]
    if f.fract() == 0.0 && f.abs() < 9.0e15 {
        return Value::from(f as i64);
    }
    serde_json::Number::from_f64(f).map_or(Value::Null, Value::Number)
}
