//! Under what a module serves a form: the type of the source AND `name@major.minor`, so two types never share an answer by
//! their version numbers.
//!
//! Pattern: Specification - [`PageQuery::pick`] is the ONE rule which served entry answers a `page`; no module writes its own.

use super::{PageQuery, Refusal, TargetType};
use crate::forms::parse_key;

/// Pattern: Value Object - the key of a served form: the source's type (`type` of the entry in `catalog/forms.json`) and the
/// form's name, major and minor (the patch never counts, as everywhere).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ServedKey {
    source_type: TargetType,
    name: String,
    major: u64,
    minor: u64,
}

impl ServedKey {
    /// The form `form_key` (`name@x.y.z`) of `source_type`; `None` for what is no form key.
    #[must_use]
    pub fn new(source_type: TargetType, form_key: &str) -> Option<Self> {
        let (name, version) = parse_key(form_key)?;
        Some(Self {
            source_type,
            name: name.to_owned(),
            major: version.major,
            minor: version.minor,
        })
    }

    /// The type of the source.
    #[must_use]
    pub fn source_type(&self) -> &TargetType {
        &self.source_type
    }

    /// Whether both are the same form (name, major, minor), whatever the type: an asker that names no type cannot tell
    /// them apart.
    #[must_use]
    pub fn same_form(&self, other: &Self) -> bool {
        self.name == other.name && self.major == other.major && self.minor == other.minor
    }

    /// Whether `query` asks for this entry: the same form, and the same type if the query names one.
    #[must_use]
    pub fn is_asked_by(&self, query: &PageQuery) -> bool {
        parse_key(&query.form).is_some_and(|(name, version)| {
            self.name == name && self.major == version.major && self.minor == version.minor
        }) && query
            .source_type
            .as_ref()
            .is_none_or(|asked| *asked == self.source_type)
    }
}

/// Pattern: Value Object - the echo of a `page` answer: the type of the entry that answered. Nothing (the empty wire
/// field, the default) = the service did not read `type`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AnsweredType(Option<TargetType>);

impl AnsweredType {
    /// The wire field `type` of the answer. What is no type counts as not read.
    #[must_use]
    pub fn read(wire: &str) -> Self {
        Self(TargetType::parse(wire))
    }

    /// The echo of a service that answers with the entry `key` ([`PageQuery::pick`]).
    #[must_use]
    pub fn of(key: &ServedKey) -> Self {
        Self(Some(key.source_type.clone()))
    }

    /// The wire field; empty = not read.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_ref().map_or("", TargetType::as_str)
    }
}

impl PageQuery {
    /// The same query, asking for the records of `source_type`.
    #[must_use]
    pub fn of_type(mut self, source_type: TargetType) -> Self {
        self.source_type = Some(source_type);
        self
    }

    /// The entry that answers this query. `served` MUST come in the order of declaration (`catalog/forms.json`): a query
    /// without a type gets the FIRST entry of that form, so an old asker keeps what it got before a second type was
    /// appended. A query with a type gets that type or `None` (`unknown-form`), never another type's records.
    pub fn pick<'a, T>(&self, served: impl IntoIterator<Item = (&'a ServedKey, T)>) -> Option<T> {
        served
            .into_iter()
            .find(|(key, _)| key.is_asked_by(self))
            .map(|(_, entry)| entry)
    }

    /// Whether an answer with this echo may be used, asked by the CALLER for every page. A query that named a type takes
    /// only the echo of that type: an empty one is a service that ignored `type` and answered by the form alone, maybe
    /// with another type's records. A query without a type takes every answer.
    ///
    /// # Errors
    /// [`Refusal`] `unknown-form` (404): the records are not of the type asked for and must not be shown.
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of this contract
    pub fn admit(&self, answered: &AnsweredType) -> Result<(), Refusal> {
        match &self.source_type {
            Some(asked) if answered.0.as_ref() != Some(asked) => Err(Refusal::of(
                "unknown-form",
                404,
                "the answer is not of the type that was asked for",
            )),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(word: &str) -> TargetType {
        TargetType::parse(word).unwrap()
    }

    fn query(form: &str) -> PageQuery {
        PageQuery {
            form: form.into(),
            ..PageQuery::default()
        }
    }

    #[test]
    fn no_type_gets_the_first_declared_and_a_type_gets_only_its_own() {
        let profile = ServedKey::new(kind("Profile"), "tiles@1.1.0").unwrap();
        let person = ServedKey::new(kind("Person"), "tiles@1.1.0").unwrap();
        let served = || [(&profile, 1), (&person, 2)];
        assert!(profile.same_form(&person) && profile != person);
        assert_eq!(query("tiles@1.1.0").pick(served()), Some(1));
        assert_eq!(query("tiles@1.1").pick(served()), Some(1));
        assert_eq!(
            query("tiles@1.1.7").of_type(kind("Person")).pick(served()),
            Some(2)
        );
        assert_eq!(
            query("tiles@1.1.0").of_type(kind("Profile")).pick(served()),
            Some(1)
        );
        assert_eq!(
            query("tiles@1.1.0").of_type(kind("Task")).pick(served()),
            None
        );
        assert_eq!(
            query("tiles@1.1.0").of_type(kind("person")).pick(served()),
            None
        );
    }

    #[test]
    fn another_name_major_or_minor_is_not_served() {
        let key = ServedKey::new(kind("Person"), "tiles@1.1.0").unwrap();
        for form in ["rows@1.1.0", "tiles@2.1.0", "tiles@1.0.0", "tiles", ""] {
            assert_eq!(query(form).pick([(&key, ())]), None, "{form}");
        }
        assert_eq!(key.source_type().as_str(), "Person");
        assert!(ServedKey::new(kind("Person"), "tiles").is_none());
        let other = ServedKey::new(kind("Person"), "tiles@1.2.0").unwrap();
        assert!(!key.same_form(&other));
    }

    #[test]
    fn a_named_type_takes_only_its_own_echo() {
        let person = ServedKey::new(kind("Person"), "tiles@1.1.0").unwrap();
        let asked = query("tiles@1.1.0").of_type(kind("Person"));
        assert_eq!(AnsweredType::of(&person).as_str(), "Person");
        assert!(asked.admit(&AnsweredType::of(&person)).is_ok());
        for wire in ["", "Profile", "person", " "] {
            assert!(asked.admit(&AnsweredType::read(wire)).is_err(), "{wire:?}");
        }
        assert_eq!(AnsweredType::default().as_str(), "");
        for wire in ["", "Profile"] {
            let plain = query("tiles@1.1.0");
            assert!(plain.admit(&AnsweredType::read(wire)).is_ok(), "{wire:?}");
        }
    }
}
