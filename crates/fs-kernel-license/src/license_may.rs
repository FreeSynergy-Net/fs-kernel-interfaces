//! What a license lets someone do.
//!
//! Pattern: Specification on the decision standard - the license answers for itself.

use fs_kernel_decision::Ruling;

use crate::{Action, Basis, Denied, Granted, License, UseContext};

impl License {
    /// May the actor of `around` do `action`?
    ///
    /// * A personal override of THAT person comes first (the answer names it as its basis) and keeps the duties the license
    ///   attaches to the action (with an `OR` and no choice: those of every alternative).
    /// * Else the license answers from its rules: yes with every duty that comes with it, no (`Prohibited`, or
    ///   `NotPermitted`: what is not stated is not allowed), or not-yet when a fact of the context, or the choice among the
    ///   alternatives of an `OR`, is missing. Never a yes without its duties.
    pub fn may(&self, action: &Action, around: &UseContext) -> Ruling<Granted, Denied> {
        if let Some(own) = self
            .overrides()
            .iter()
            .find(|o| o.lets(around.actor(), action))
        {
            // An override widens WHAT may be done; the duties the license attaches to that action stay.
            let duties = self.duties_attached(action);
            return Ruling::Yes(Granted::on(Basis::Override(own.claim().clone()), duties));
        }
        let branch = match self.answering() {
            Ok(branch) => branch,
            Err(pending) => return Ruling::NotYet(pending),
        };
        match branch.policy().grants(action, around) {
            Ruling::Yes(duties) => Ruling::Yes(Granted::on(self.basis(), duties)),
            Ruling::No(denial) => Ruling::No(Denied::new(action.clone(), denial)),
            Ruling::NotYet(pending) => Ruling::NotYet(pending),
            Ruling::Nothing => Ruling::Nothing,
        }
    }

    /// What this license's answers stand on: the chosen alternative of an `OR`, else its name.
    #[must_use]
    pub fn basis(&self) -> Basis {
        Basis::License(self.chosen().or(self.name()).cloned())
    }
}
