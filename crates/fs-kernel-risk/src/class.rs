//! `RiskClass`: how much a call can hurt, and what a person can release.
//!
//! Pattern: Value Object - a closed set of classes with the facts about each.

use crate::Mark;

/// How much a call can hurt. There is deliberately no class "harmless": reading needs a release too
/// (ADR 0054, "Lesen ist nicht harmlos").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RiskClass {
    /// Reads. Not harmless: what it reads may be a secret or sensitive (ADR 0029), which the engine
    /// decides at the object, never the generator.
    Read,
    /// Adds something, changes nothing that exists.
    Add,
    /// Changes something that exists.
    Change,
    /// Deletes or cannot be undone.
    Destructive,
    /// Acts in the person's name (send, report outward). Asks every time.
    ActsInName,
    /// Never becomes a tool or resource (secret, admin, engine only).
    Excluded,
    /// No mark. Counts as destructive: asks every time.
    Unknown,
}

impl RiskClass {
    /// Name in mark files and in `_meta`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Add => "add",
            Self::Change => "change",
            Self::Destructive => "destructive",
            Self::ActsInName => "acts-in-name",
            Self::Excluded => "excluded",
            Self::Unknown => "unknown",
        }
    }

    /// Parse a name from a mark file; `None` for anything else (never a silent default).
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        [
            Self::Read,
            Self::Add,
            Self::Change,
            Self::Destructive,
            Self::ActsInName,
            Self::Excluded,
            Self::Unknown,
        ]
        .into_iter()
        .find(|c| c.as_str() == s)
    }

    /// The class of a mark that may be missing: no mark is `Unknown`. The ONE place that says so; a source answers `None`
    /// for "no mark", which stays distinct from a mark that says `Unknown` (the generator lists only the first as unmarked).
    #[must_use]
    pub fn of_mark(mark: Option<&Mark>) -> Self {
        mark.map_or(Self::Unknown, |m| m.class)
    }

    /// Classes with no "always allow" (ADR 0054): destructive, in the person's name, and unknown.
    #[must_use]
    pub fn asks_always(self) -> bool {
        matches!(self, Self::Destructive | Self::ActsInName | Self::Unknown)
    }

    /// Whether a person can ever release this class (let it go ahead without being asked each time): only the classes that
    /// do not ask always and are not excluded, that is `Read`, `Add` and `Change`. A security FLOOR (§7a.10): derived from
    /// [`Self::asks_always`], never a second list, and no profile or release may weaken it.
    #[must_use]
    pub fn releasable(self) -> bool {
        !self.asks_always() && self != Self::Excluded
    }
}

#[cfg(test)]
mod tests {
    use super::RiskClass;

    /// A new class must be named here, which forces a decision whether it can be released: this `match` has no `_` arm,
    /// so adding a variant does not compile until it is listed, and the floor (`releasable`) is checked against it.
    fn expected_releasable(class: RiskClass) -> bool {
        match class {
            RiskClass::Read | RiskClass::Add | RiskClass::Change => true,
            RiskClass::Destructive
            | RiskClass::ActsInName
            | RiskClass::Excluded
            | RiskClass::Unknown => false,
        }
    }

    const ALL: [RiskClass; 7] = [
        RiskClass::Read,
        RiskClass::Add,
        RiskClass::Change,
        RiskClass::Destructive,
        RiskClass::ActsInName,
        RiskClass::Excluded,
        RiskClass::Unknown,
    ];

    #[test]
    fn no_class_is_releasable_by_default() {
        for class in ALL {
            assert_eq!(class.releasable(), expected_releasable(class), "{class:?}");
            assert_eq!(RiskClass::parse(class.as_str()), Some(class));
        }
    }
}
