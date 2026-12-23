//! The answer of `people.names.find`: a page of names.
//!
//! Pattern: Value Object (rows plus the place of the next page; no agent mark, no other fact).

use fs_kernel_types::{BasicValue as _, PageCursor, Reference};

use super::lines::{Block, blocks, once};
use super::{DisplayName, NamesWireError};

/// One row: a person and her display name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonName {
    person: Reference,
    name: DisplayName,
}

impl PersonName {
    /// Build a row.
    #[must_use]
    pub fn new(person: Reference, name: DisplayName) -> Self {
        Self { person, name }
    }

    /// The person.
    #[must_use]
    pub fn person(&self) -> &Reference {
        &self.person
    }

    /// The display name.
    #[must_use]
    pub fn name(&self) -> &DisplayName {
        &self.name
    }
}

/// A page of rows and, when more pages follow, where the next one starts (absent = last page).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonNamesPage {
    rows: Vec<PersonName>,
    next: Option<PageCursor>,
}

impl PersonNamesPage {
    /// Build a page. A cursor with an empty text is no cursor (the last page).
    #[must_use]
    pub fn new(rows: Vec<PersonName>, next: Option<PageCursor>) -> Self {
        Self {
            rows,
            next: next.filter(|c| !c.0.trim().is_empty()),
        }
    }

    /// The rows of this page.
    #[must_use]
    pub fn rows(&self) -> &[PersonName] {
        &self.rows
    }

    /// Where the next page starts; `None` on the last page.
    #[must_use]
    pub fn next(&self) -> Option<&PageCursor> {
        self.next.as_ref()
    }

    /// The wire text: records separated by ONE blank line, then, after a blank line, `cursor=<opaque>` when more pages follow.
    /// A line break inside the cursor becomes a space, so it stays one line. No rows and no cursor: the empty text.
    #[must_use]
    pub fn encode(&self) -> String {
        let mut parts: Vec<String> = self
            .rows
            .iter()
            .map(|r| format!("person={}\nname={}", r.person.canonical(), r.name.text()))
            .collect();
        if let Some(cursor) = &self.next {
            parts.push(format!(
                "cursor={}",
                cursor.0.split(['\r', '\n']).collect::<Vec<_>>().join(" ")
            ));
        }
        parts.join("\n\n")
    }

    /// Parse the wire text once at the edge.
    ///
    /// # Errors
    /// [`NamesWireError`] for a line outside the grammar (any key but `person`, `name`, `cursor`), a record without exactly one
    /// good `person` and `name`, or a `cursor` that is empty, repeated or not alone in the last block.
    pub fn parse(text: &str) -> Result<Self, NamesWireError> {
        let mut all = blocks(text)?;
        let cursor = match all.last() {
            Some(last) if last.iter().any(|(k, _)| *k == "cursor") => all.pop(),
            _ => None,
        };
        let next = cursor.map(|b| one_cursor(&b)).transpose()?;
        let rows = all.iter().map(row).collect::<Result<Vec<_>, _>>()?;
        Ok(Self::new(rows, next))
    }
}

fn one_cursor(block: &Block<'_>) -> Result<PageCursor, NamesWireError> {
    match (block.as_slice(), once(block, "cursor")) {
        ([_], Some(value)) if !value.trim().is_empty() => Ok(PageCursor(value.to_owned())),
        _ => Err(NamesWireError::Cursor),
    }
}

fn row(block: &Block<'_>) -> Result<PersonName, NamesWireError> {
    if block.len() != 2 {
        return Err(NamesWireError::Line);
    }
    let person = once(block, "person")
        .and_then(|p| Reference::parse(p).ok())
        .ok_or(NamesWireError::Person)?;
    let name = once(block, "name")
        .and_then(DisplayName::new)
        .ok_or(NamesWireError::Name)?;
    Ok(PersonName::new(person, name))
}
