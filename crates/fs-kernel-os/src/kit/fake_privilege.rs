//! The fake privilege.
//!
//! Pattern: Test double (recording) - counts prompts and runs; never needs a real prompt (a CI elevation seam is CI-only,
//! never shipped).

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use fs_kernel_interfaces::module::Refusal;

use super::PrivilegeFixture;
use crate::{ElevatedRun, ElevationEnd, ElevationStage, Ended, Privilege};

/// Pattern: Test double (recording) - a [`Privilege`] that records.
pub struct FakePrivilege {
    run: ElevatedRun,
    prompts: AtomicUsize,
    ran: AtomicUsize,
    refuse_next: AtomicBool,
    cached: bool,
    agreed_before: AtomicBool,
    fail_next: AtomicBool,
    late_asking: bool,
    cancel_as_failed: bool,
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
            cached: false,
            agreed_before: AtomicBool::new(false),
            fail_next: AtomicBool::new(false),
            late_asking: false,
            cancel_as_failed: false,
        }
    }

    /// The MUTANT the row K4 must catch: it asks once and remembers the yes.
    #[must_use]
    pub fn with_cached_yes(mut self) -> Self {
        self.cached = true;
        self
    }

    /// The MUTANT the row K12 must catch: `Asking` is reported only after the run started.
    #[must_use]
    pub fn with_late_asking(mut self) -> Self {
        self.late_asking = true;
        self
    }

    /// The MUTANT the row K12 must catch: a refused dialog is reported as a failed run.
    #[must_use]
    pub fn with_cancel_as_failed(mut self) -> Self {
        self.cancel_as_failed = true;
        self
    }
}

impl Privilege for FakePrivilege {
    fn ask(&self, run: &ElevatedRun) -> Result<Ended, Refusal> {
        self.ask_observed(run, &mut |_| {})
    }

    fn ask_observed(
        &self,
        _run: &ElevatedRun,
        observe: &mut dyn FnMut(ElevationStage),
    ) -> Result<Ended, Refusal> {
        let remembered = self.cached && self.agreed_before.load(Ordering::SeqCst);
        if !remembered {
            if !self.late_asking {
                observe(ElevationStage::Asking);
            }
            self.prompts.fetch_add(1, Ordering::SeqCst);
            if self.refuse_next.swap(false, Ordering::SeqCst) {
                let end = if self.cancel_as_failed {
                    ElevationEnd::Ran(Ended::Failed)
                } else {
                    ElevationEnd::Cancelled
                };
                observe(ElevationStage::Ended(end));
                return Err(Refusal::forbidden("the person refused"));
            }
            self.agreed_before.store(true, Ordering::SeqCst);
        }
        self.ran.fetch_add(1, Ordering::SeqCst);
        if !remembered && self.late_asking {
            observe(ElevationStage::Asking);
        }
        observe(ElevationStage::Running);
        let ended = if self.fail_next.swap(false, Ordering::SeqCst) {
            Ended::Failed
        } else {
            Ended::Succeeded
        };
        observe(ElevationStage::Ended(ElevationEnd::Ran(ended)));
        Ok(ended)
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

    fn fail_next_run(&self) {
        self.fail_next.store(true, Ordering::SeqCst);
    }

    fn ran(&self) -> usize {
        self.ran.load(Ordering::SeqCst)
    }
}
