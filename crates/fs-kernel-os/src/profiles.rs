//! Distro profiles.
//!
//! Pattern: Value Object (data) - a distro (`rocky`, `ubuntu`) is a profile that names a code family by name and the
//! `os-release` words it matches. A profile adds no code and no part; one that names an unknown family fits nothing. The
//! default set is data (`data/distro-profiles.toml`), replaceable by the caller.

use fs_kernel_interfaces::object::Host;
use fs_kernel_types::contract_name::CheckedName;

use crate::{DistroWord, FamilyName, ProfileName};

/// The `Host` fact that holds the `ID` of os-release.
pub const FACT_ID: &str = "os-release.id";
/// The `Host` fact that holds the words of `ID_LIKE`, separated by spaces.
pub const FACT_ID_LIKE: &str = "os-release.id-like";

/// The default set, as data.
const DEFAULT_TOML: &str = include_str!("../data/distro-profiles.toml");

/// Pattern: Value Object - one distro profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DistroProfile {
    name: ProfileName,
    words: Vec<DistroWord>,
    family: FamilyName,
}

impl DistroProfile {
    /// The profile `name`: a host whose `ID` or one `ID_LIKE` word is in `words` is of `family`.
    #[must_use]
    pub fn new(name: ProfileName, words: Vec<DistroWord>, family: FamilyName) -> Self {
        Self {
            name,
            words,
            family,
        }
    }

    /// Its name.
    #[must_use]
    pub fn name(&self) -> &ProfileName {
        &self.name
    }

    /// The code family it names.
    #[must_use]
    pub fn family(&self) -> &FamilyName {
        &self.family
    }

    /// Whether `host` says it is one of the words of this profile (`ID` or `ID_LIKE`).
    #[must_use]
    pub fn matches(&self, host: &Host) -> bool {
        let said = |fact: &str| {
            host.facts
                .iter()
                .filter(|value| value.path == fact)
                .flat_map(|value| value.text.split_whitespace())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        let mut heard = said(FACT_ID);
        heard.extend(said(FACT_ID_LIKE));
        self.words
            .iter()
            .any(|word| heard.iter().any(|h| h == word.as_str()))
    }
}

/// Pattern: Value Object (data) - why a profile table could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileTableError(String);

impl std::fmt::Display for ProfileTableError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "distro profile table: {}", self.0)
    }
}

impl std::error::Error for ProfileTableError {}

/// Pattern: Value Object (data) - a table of distro profiles.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DistroProfiles(Vec<DistroProfile>);

impl DistroProfiles {
    /// No profile: every distro must be a code family itself.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// The shipped default set (data; a caller may bring its own with [`DistroProfiles::from_toml`]).
    ///
    /// # Panics
    /// Never: the shipped table is checked by a test.
    #[must_use]
    pub fn defaults() -> Self {
        Self::from_toml(DEFAULT_TOML).expect("the shipped distro profile table is valid")
    }

    /// Reads `[[profile]]` tables with `name`, `matches` (words) and `family`.
    ///
    /// # Errors
    /// The text is not TOML, or a row lacks a field or has a name of a wrong form.
    pub fn from_toml(text: &str) -> Result<Self, ProfileTableError> {
        let bad = |why: &str| ProfileTableError(why.to_owned());
        let table: toml::Table = text.parse().map_err(|_| bad("not TOML"))?;
        let rows = table
            .get("profile")
            .and_then(toml::Value::as_array)
            .ok_or_else(|| bad("no [[profile]] rows"))?;
        let mut all = Vec::new();
        for row in rows {
            let word = |key: &str| row.get(key).and_then(toml::Value::as_str);
            let name = word("name")
                .and_then(|t| ProfileName::parse(t).ok())
                .ok_or_else(|| bad("a profile has no valid name"))?;
            let family = word("family")
                .and_then(|t| FamilyName::parse(t).ok())
                .ok_or_else(|| bad("a profile has no valid family"))?;
            let words = row
                .get("matches")
                .and_then(toml::Value::as_array)
                .ok_or_else(|| bad("a profile has no matches"))?
                .iter()
                .map(|w| w.as_str().and_then(|t| DistroWord::parse(t).ok()))
                .collect::<Option<Vec<_>>>()
                .filter(|w| !w.is_empty())
                .ok_or_else(|| bad("a profile has a bad matches word"))?;
            all.push(DistroProfile::new(name, words, family));
        }
        Ok(Self(all))
    }

    /// The profiles.
    #[must_use]
    pub fn rows(&self) -> &[DistroProfile] {
        &self.0
    }

    /// The families that the profiles matching `host` name.
    pub fn named_for<'a>(&'a self, host: &'a Host) -> impl Iterator<Item = &'a FamilyName> {
        self.0
            .iter()
            .filter(|profile| profile.matches(host))
            .map(DistroProfile::family)
    }
}
