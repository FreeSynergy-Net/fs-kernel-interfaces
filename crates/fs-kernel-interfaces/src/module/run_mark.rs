//! Which run a context is the seat of, and who started it: the run mark, stamped by the door only.
//!
//! Pattern: Value Object + Context Object stamp - the mark is one value the door writes once, keep-first, as it writes the
//! initiator and the module seat. Deviation: the run is named by an [`ObjectRef`] (kind + id of the run object), because no
//! run-id type exists; [`Context::run`] stays the NAME of the permit profile and is not this.

use fs_kernel_types::PersonRef;

use super::Context;
use crate::object::ObjectRef;

/// Pattern: Value Object - the run a context sits in and the person who started it, as the door attested. Never read from
/// an argument, the frame or the wire; nothing of it is serialised.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunMark {
    run: ObjectRef,
    starter: PersonRef,
}

impl RunMark {
    /// The mark of `run`, started by `starter`. Only the door builds one, from what it attested.
    #[must_use]
    pub fn new(run: ObjectRef, starter: PersonRef) -> Self {
        Self { run, starter }
    }

    /// The run object.
    #[must_use]
    pub fn run(&self) -> &ObjectRef {
        &self.run
    }

    /// The person who started the run.
    #[must_use]
    pub fn starter(&self) -> &PersonRef {
        &self.starter
    }
}

impl Context {
    /// The same context, stamped with its run mark. ONLY the door calls this, with what IT attested (never from an argument,
    /// the frame or the wire; nothing of it is sent over a wire). A context that already has a mark KEEPS it, as at
    /// [`Context::started_by`]: replacing it could pass a run off as another run or another starter.
    #[must_use]
    pub fn with_run_mark(mut self, mark: RunMark) -> Self {
        self.run_mark.get_or_insert_with(|| Box::new(mark));
        self
    }

    /// The run mark the door wrote; `None` = no mark (a person outside a run, or a door that did not write one). Whoever
    /// needs the run source reads `None` as `run-source-missing`, never as "no run needed".
    #[must_use]
    pub fn run_mark(&self) -> Option<&RunMark> {
        self.run_mark.as_deref()
    }
}
