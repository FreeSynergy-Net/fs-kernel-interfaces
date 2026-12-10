//! What a consumer shows for a person: the name and, if there is one, a second line.
//!
//! Pattern: Value Object (read from the current view, never stored by the consumer).

use crate::person_directory_v1::{ContactAddress, PersonView};

/// The display name of a person and an optional second line (the preferred address), from the CURRENT view of the
/// directory (ADR 0085 rule 3: a consumer shows it, it never stores it).
///
/// Not the `person_directory_v1::Excerpt` (the frozen document excerpt); this one is for screens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayExcerpt {
    name: String,
    second_line: Option<String>,
}

impl DisplayExcerpt {
    /// Build from the current view: the display name, and the preferred address as the second line.
    #[must_use]
    pub fn of_view(view: &PersonView) -> Self {
        Self {
            name: view.display.clone(),
            second_line: view.address.as_ref().map(ContactAddress::canonical),
        }
    }

    /// Build from a name and an optional second line (for fakes and adapters that have no `PersonView`).
    #[must_use]
    pub fn new(name: &str, second_line: Option<&str>) -> Self {
        Self {
            name: name.to_owned(),
            second_line: second_line.map(str::to_owned),
        }
    }

    /// The display name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The second line (the preferred address), if the view has one and may show it.
    #[must_use]
    pub fn second_line(&self) -> Option<&str> {
        self.second_line.as_deref()
    }
}
