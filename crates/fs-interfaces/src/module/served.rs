//! Under what a module serves a form: the type of the source AND `name@major.minor`, so two types never share an answer by
//! their version numbers.
//!
//! Pattern: Specification - [`PageQuery::pick`] is the ONE rule which served entry answers a `page`; no module writes its own.

use super::{PageQuery, TargetType};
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
}
