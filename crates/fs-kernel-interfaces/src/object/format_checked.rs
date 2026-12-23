//! A reading that kept every rule, and the commands it makes.
//!
//! Pattern: Typestate (a token only the check can make) - only [`Reading::checked`](super::Reading::checked) makes a
//! [`CheckedReading`], and only a [`CheckedReading`] turns a [`Made`] into a [`Command`]. So "checked before the first
//! command" cannot be forgotten, like `Asked` -> `Cleared`. Deviation: none.

use super::{Command, LeftOut, Made};
use crate::module::CommandFacts;

/// Pattern: Typestate - a reading that kept every rule; each thing with the declared facts of its command.
/// Read only: nothing can be added or changed after the check.
#[derive(Debug)]
#[must_use = "nothing of the file is made before its commands are sent"]
pub struct CheckedReading {
    steps: Vec<(Made, CommandFacts)>,
    left_out: Vec<LeftOut>,
}

impl CheckedReading {
    /// Only the check makes this.
    pub(super) fn new(steps: Vec<(Made, CommandFacts)>, left_out: Vec<LeftOut>) -> Self {
        Self { steps, left_out }
    }

    /// The things to make, in the order they must be sent.
    pub fn steps(&self) -> impl Iterator<Item = ImportStep<'_>> {
        self.steps
            .iter()
            .map(|(made, facts)| ImportStep { made, facts })
    }

    /// What the format could not carry into our model.
    #[must_use]
    pub fn left_out(&self) -> &[LeftOut] {
        &self.left_out
    }
}

/// Pattern: Factory Method - ONE thing of a checked reading, ready to become its command.
#[derive(Clone, Copy, Debug)]
pub struct ImportStep<'a> {
    made: &'a Made,
    facts: &'a CommandFacts,
}

impl ImportStep<'_> {
    /// The thing; the receiving end keeps the id the module gives for its [`Made::place`].
    #[must_use]
    pub fn made(&self) -> &Made {
        self.made
    }

    /// The command for it. Kind (the name of the type description, what a link routes by), activity and key are the
    /// module's declaration. A new record names no record; an added thing names the id that `record_of` gives for
    /// the earlier place it is added to - the receiving end keeps those ids, a format never names one. The command
    /// has no sender; the receiving end stamps it.
    ///
    /// `None`: `record_of` has no id for [`Made::onto`] (the module did not make that thing), so this one is not
    /// sent.
    #[must_use]
    pub fn command(&self, record_of: impl FnOnce(u32) -> Option<String>) -> Option<Command> {
        let mut command = Command::new(
            self.facts.kind.clone(),
            &self.facts.activity,
            &self.facts.key,
        );
        if let Some(onto) = self.made.onto {
            command = command.on(&record_of(onto)?);
        }
        command.what.args.clone_from(&self.made.values);
        Some(command)
    }
}
