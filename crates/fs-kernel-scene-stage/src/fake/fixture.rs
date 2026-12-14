//! The fake is its own conformance fixture.
//!
//! Pattern: Adapter (the fake adapts itself to the fixture of the rules); the signals the rules want to see are queued here.

use super::stage::FakeStage;
use crate::conformance::ConformanceFixture;
use crate::{Signal, Stage};
use fs_kernel_fixture_kit::Supported;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

/// Makes empty fake stages and queues the signals they report.
#[derive(Clone, Default)]
pub struct FakeStageFixture {
    waiting: Arc<Mutex<VecDeque<Signal>>>,
}

impl FakeStageFixture {
    /// A fixture with nothing queued.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A fresh stage of the concrete type (the trait object of [`ConformanceFixture::stage`] without the box).
    #[must_use]
    pub fn fresh(&self) -> FakeStage {
        self.waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
        FakeStage::with_queue(Arc::clone(&self.waiting))
    }
}

impl ConformanceFixture for FakeStageFixture {
    fn stage(&self) -> Box<dyn Stage> {
        Box::new(self.fresh())
    }

    fn cause(&self, _stage: &mut dyn Stage, signal: &Signal) -> Supported {
        self.waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back(signal.clone());
        Supported::Done
    }
}
