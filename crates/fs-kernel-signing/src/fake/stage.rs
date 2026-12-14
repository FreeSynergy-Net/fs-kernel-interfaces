//! The fake stage: a shelf of `Staged`, found under the hash of their proof.
//!
//! Pattern: Port adapter (in memory).

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::{Digest, Stage, Staged};

/// What waits, by the hash of its proof.
#[derive(Debug, Default, Clone)]
pub struct FakeStage {
    shelf: BTreeMap<Digest, Arc<Staged>>,
}

impl FakeStage {
    /// An empty stage.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The same stage with `staged` waiting under the hash of its proof.
    #[must_use]
    pub fn holding(mut self, staged: Arc<Staged>) -> Self {
        self.shelf
            .insert(staged.verified().digest().clone(), staged);
        self
    }
}

impl Stage for FakeStage {
    fn staged(&self, digest: &Digest) -> Option<Arc<Staged>> {
        self.shelf.get(digest).cloned()
    }
}
