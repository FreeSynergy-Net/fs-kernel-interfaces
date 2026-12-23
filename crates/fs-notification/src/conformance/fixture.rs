//! What an outlet under test offers to the rules.
//!
//! Pattern: Adapter (the rules talk to these traits, an implementor adapts itself to them).

pub use fs_kernel_fixture_kit::Report;

use crate::{Form, NoteId, Outlet};

/// Pattern: Adapter - an [`Outlet`] the rules may also look into: what it shows right now.
pub trait ObservedOutlet: Outlet {
    /// The ids shown in this form, oldest first. `None` = this outlet cannot be looked into: the rules that need it say
    /// "cannot verify" (never a pass).
    fn shown(&self, _form: Form) -> Option<Vec<NoteId>> {
        None
    }
}

/// Pattern: Adapter - a way to get a fresh outlet with nothing shown.
pub trait OutletFixture: Send + Sync {
    /// A new outlet that shows nothing yet.
    fn outlet(&self) -> Box<dyn ObservedOutlet>;
}
