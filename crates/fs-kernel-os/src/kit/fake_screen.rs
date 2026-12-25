//! The fake screen source.
//!
//! Pattern: Null Object / test double - lists what it was told, or refuses.

use crate::{OsRefusal, ScreenInfo, ScreenSource, WindowInfo};

/// Pattern: Test double - a [`ScreenSource`] with fixed lists, or one that cannot be asked.
pub struct FakeScreen(Result<(Vec<ScreenInfo>, Vec<WindowInfo>), OsRefusal>);

impl FakeScreen {
    /// A source that lists `screens` and `windows`.
    #[must_use]
    pub fn listing(screens: Vec<ScreenInfo>, windows: Vec<WindowInfo>) -> Self {
        Self(Ok((screens, windows)))
    }

    /// A source that cannot be asked, with `why`.
    #[must_use]
    pub fn blind(why: OsRefusal) -> Self {
        Self(Err(why))
    }
}

impl ScreenSource for FakeScreen {
    fn screens(&self) -> Result<Vec<ScreenInfo>, OsRefusal> {
        self.0.clone().map(|(screens, _)| screens)
    }

    fn windows(&self) -> Result<Vec<WindowInfo>, OsRefusal> {
        self.0.clone().map(|(_, windows)| windows)
    }
}
