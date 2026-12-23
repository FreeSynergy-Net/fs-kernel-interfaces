//! The answer of `people.names.get`.
//!
//! Pattern: Value Object (who, what name, the human/AI mark as the three-way answer; no other fact).

use fs_kernel_decision::Answer;
use fs_kernel_types::{BasicValue as _, Reference};

use super::lines::{blocks, once};
use super::{DisplayName, NamesWireError};

/// The display name of ONE person and whether it is an agent (an AI): `Yes` an AI, `No` a human, `Open` not known. `Open` is
/// the only word for "not known"; a consumer reads it as "not a known human".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonNamesAnswer {
    person: Reference,
    name: DisplayName,
    agent: Answer,
}

impl PersonNamesAnswer {
    /// Build the answer.
    #[must_use]
    pub fn new(person: Reference, name: DisplayName, agent: Answer) -> Self {
        Self {
            person,
            name,
            agent,
        }
    }

    /// The person the answer is about.
    #[must_use]
    pub fn person(&self) -> &Reference {
        &self.person
    }

    /// The display name.
    #[must_use]
    pub fn name(&self) -> &DisplayName {
        &self.name
    }

    /// Whether the person is an agent: `Yes` AI, `No` human, `Open` not known.
    #[must_use]
    pub fn agent(&self) -> Answer {
        self.agent
    }

    /// The wire text: `person=`, `name=`, `agent=<yes|no|unknown>`, one per line.
    #[must_use]
    pub fn encode(&self) -> String {
        let agent = match self.agent {
            Answer::Yes => "yes",
            Answer::No => "no",
            Answer::Open => "unknown",
        };
        format!(
            "person={}\nname={}\nagent={agent}",
            self.person.canonical(),
            self.name.text()
        )
    }

    /// Parse the wire text once at the edge. The agent word is `Yes`/`No` only for exactly `yes`/`no`; `unknown`, a missing,
    /// repeated or malformed `agent` is `Open`, never a human.
    ///
    /// # Errors
    /// [`NamesWireError`] for a line outside the grammar (any key but the three), a missing or repeated `person` or `name`, a bad
    /// reference, a blank name, or more than one block.
    pub fn parse(text: &str) -> Result<Self, NamesWireError> {
        let mut all = blocks(text)?;
        let block = all
            .pop()
            .filter(|_| all.is_empty())
            .ok_or(NamesWireError::Line)?;
        if block
            .iter()
            .any(|(k, _)| !matches!(*k, "person" | "name" | "agent"))
        {
            return Err(NamesWireError::Line);
        }
        let person = once(&block, "person")
            .and_then(|p| Reference::parse(p).ok())
            .ok_or(NamesWireError::Person)?;
        let name = once(&block, "name")
            .and_then(DisplayName::new)
            .ok_or(NamesWireError::Name)?;
        let agent = match once(&block, "agent") {
            Some("yes") => Answer::Yes,
            Some("no") => Answer::No,
            _ => Answer::Open,
        };
        Ok(Self::new(person, name, agent))
    }
}
