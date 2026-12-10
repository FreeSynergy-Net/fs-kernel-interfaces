//! The audience of a declared command.
//!
//! Pattern: Adapter - a declared command answers who may send it as an [`Audience`] (the flag `human_only` stays).

use fs_interfaces::module::{Audience, HasAudience};

use crate::DeclaredCommand;

impl HasAudience for DeclaredCommand {
    fn audience(&self) -> Audience {
        Audience::from_human_only(self.human_only)
    }
}
