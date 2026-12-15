//! The fake activity source.
//!
//! Pattern: Null Object / test double - answers what it was told.

use crate::{Activity, ActivitySource};

/// Pattern: Test double - an [`ActivitySource`] with a fixed answer.
pub struct FakeActivity(Activity);

impl FakeActivity {
    /// A source that always answers `answer`.
    #[must_use]
    pub fn answering(answer: Activity) -> Self {
        Self(answer)
    }
}

impl ActivitySource for FakeActivity {
    fn now(&self) -> Activity {
        self.0.clone()
    }
}
