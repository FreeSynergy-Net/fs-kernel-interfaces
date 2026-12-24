//! The fake privilege.
//!
//! Pattern: Test double (recording) - counts prompts and runs; never needs a real prompt (a CI elevation seam is CI-only,
//! never shipped).

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::OsRefusal;

use super::PrivilegeFixture;
use crate::{ElevatedRun, ElevationEnd, ElevationStage, Ended, Finished, Privilege, RunOutput};

/// Pattern: Value Object - the ONE deliberate bug a fake carries (or none); a mutant row must turn red.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mutant {
    None,
    CachedYes,
    LateAsking,
    CancelAsFailed,
    NotAskedAsCancelled,
}

/// Pattern: Test double (recording) - a [`Privilege`] that records.
pub struct FakePrivilege {
    run: ElevatedRun,
    prompts: AtomicUsize,
    ran: AtomicUsize,
    refuse_next: AtomicBool,
    mutant: Mutant,
    agreed_before: AtomicBool,
    fail_next: AtomicBool,
    time_out_next: AtomicBool,
    unaskable_next: AtomicBool,
    block_next: AtomicBool,
    said: Vec<u8>,
}

impl FakePrivilege {
    /// A fake whose fixture run is `run`; it asks the person every time.
    #[must_use]
    pub fn new(run: ElevatedRun) -> Self {
        Self {
            run,
            prompts: AtomicUsize::new(0),
            ran: AtomicUsize::new(0),
            refuse_next: AtomicBool::new(false),
            mutant: Mutant::None,
            agreed_before: AtomicBool::new(false),
            fail_next: AtomicBool::new(false),
            time_out_next: AtomicBool::new(false),
            unaskable_next: AtomicBool::new(false),
            block_next: AtomicBool::new(false),
            said: Vec::new(),
        }
    }

    /// The raw bytes the fake run says (cleaned and bounded by [`RunOutput`] on the way out).
    #[must_use]
    pub fn saying(mut self, raw: &[u8]) -> Self {
        self.said = raw.to_vec();
        self
    }

    /// The MUTANT the row K4 must catch: it asks once and remembers the yes.
    #[must_use]
    pub fn with_cached_yes(mut self) -> Self {
        self.mutant = Mutant::CachedYes;
        self
    }

    /// The MUTANT the row K12 must catch: `Asking` is reported only after the run started.
    #[must_use]
    pub fn with_late_asking(mut self) -> Self {
        self.mutant = Mutant::LateAsking;
        self
    }

    /// The MUTANT the row K12 must catch: a refused dialog is reported as a failed run.
    #[must_use]
    pub fn with_cancel_as_failed(mut self) -> Self {
        self.mutant = Mutant::CancelAsFailed;
        self
    }

    /// The MUTANT the row K12 must catch: a dialog that could not be shown is reported as the person cancelling.
    #[must_use]
    pub fn with_not_asked_as_cancelled(mut self) -> Self {
        self.mutant = Mutant::NotAskedAsCancelled;
        self
    }
}

impl Privilege for FakePrivilege {
    fn ask(&self, run: &ElevatedRun) -> Result<Finished, OsRefusal> {
        self.ask_observed(run, &mut |_| {})
    }

    fn ask_observed(
        &self,
        _run: &ElevatedRun,
        observe: &mut dyn FnMut(ElevationStage),
    ) -> Result<Finished, OsRefusal> {
        if self.unaskable_next.swap(false, Ordering::SeqCst) {
            let end = if self.mutant == Mutant::NotAskedAsCancelled {
                ElevationEnd::Cancelled
            } else {
                ElevationEnd::NotAsked
            };
            observe(ElevationStage::Ended(end));
            return Err(OsRefusal::forbidden("no dialog could be shown"));
        }
        if self.block_next.swap(false, Ordering::SeqCst) {
            observe(ElevationStage::Ended(ElevationEnd::Blocked));
            return Err(OsRefusal::forbidden("refused by policy"));
        }
        let remembered =
            self.mutant == Mutant::CachedYes && self.agreed_before.load(Ordering::SeqCst);
        if !remembered {
            if self.mutant != Mutant::LateAsking {
                observe(ElevationStage::Asking);
            }
            self.prompts.fetch_add(1, Ordering::SeqCst);
            if self.refuse_next.swap(false, Ordering::SeqCst) {
                let end = if self.mutant == Mutant::CancelAsFailed {
                    ElevationEnd::Ran(Ended::Failed)
                } else {
                    ElevationEnd::Cancelled
                };
                observe(ElevationStage::Ended(end));
                return Err(OsRefusal::forbidden("the person refused"));
            }
            self.agreed_before.store(true, Ordering::SeqCst);
        }
        self.ran.fetch_add(1, Ordering::SeqCst);
        if !remembered && self.mutant == Mutant::LateAsking {
            observe(ElevationStage::Asking);
        }
        observe(ElevationStage::Running);
        let ended = if self.time_out_next.swap(false, Ordering::SeqCst) {
            Ended::TimedOut
        } else if self.fail_next.swap(false, Ordering::SeqCst) {
            Ended::Failed
        } else {
            Ended::Succeeded
        };
        observe(ElevationStage::Ended(ElevationEnd::Ran(ended)));
        Ok(Finished::new(ended, None, RunOutput::from_tail(&self.said)))
    }
}

impl PrivilegeFixture for FakePrivilege {
    fn privilege(&self) -> &dyn Privilege {
        self
    }

    fn run(&self) -> ElevatedRun {
        self.run.clone()
    }

    fn refuse_next_prompt(&self) {
        self.refuse_next.store(true, Ordering::SeqCst);
    }

    fn prompts(&self) -> usize {
        self.prompts.load(Ordering::SeqCst)
    }

    fn unaskable_next(&self) {
        self.unaskable_next.store(true, Ordering::SeqCst);
    }

    fn block_next(&self) {
        self.block_next.store(true, Ordering::SeqCst);
    }

    fn time_out_next_run(&self) {
        self.time_out_next.store(true, Ordering::SeqCst);
    }

    fn fail_next_run(&self) {
        self.fail_next.store(true, Ordering::SeqCst);
    }

    fn ran(&self) -> usize {
        self.ran.load(Ordering::SeqCst)
    }
}
