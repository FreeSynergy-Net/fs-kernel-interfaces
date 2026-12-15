//! The fake privilege.
//!
//! Pattern: Test double (recording) - counts prompts and runs; never needs a real prompt (a CI elevation seam is CI-only,
//! never shipped).

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use fs_kernel_interfaces::module::Refusal;

use super::PrivilegeFixture;
use crate::{ElevatedRun, Ended, Privilege};

/// Pattern: Test double (recording) - a [`Privilege`] that records.
pub struct FakePrivilege {
    run: ElevatedRun,
    prompts: AtomicUsize,
    ran: AtomicUsize,
    refuse_next: AtomicBool,
    cached: bool,
    agreed_before: AtomicBool,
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
        }
    }

    /// The MUTANT the row K4 must catch: it asks once and remembers the yes.
    #[must_use]
    pub fn with_cached_yes(mut self) -> Self {
        self.cached = true;
        self
    }
}

impl Privilege for FakePrivilege {
    fn ask(&self, _run: &ElevatedRun) -> Result<Ended, Refusal> {
        let remembered = self.cached && self.agreed_before.load(Ordering::SeqCst);
        if !remembered {
            self.prompts.fetch_add(1, Ordering::SeqCst);
            if self.refuse_next.swap(false, Ordering::SeqCst) {
                return Err(Refusal::forbidden("the person refused"));
            }
            self.agreed_before.store(true, Ordering::SeqCst);
        }
        self.ran.fetch_add(1, Ordering::SeqCst);
        Ok(Ended::Succeeded)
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

    fn ran(&self) -> usize {
        self.ran.load(Ordering::SeqCst)
    }
}
