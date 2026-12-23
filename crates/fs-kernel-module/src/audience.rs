//! The audience of a declared command.
//!
//! Pattern: Adapter - a declared command answers who may send it as an [`Audience`] (the flags `human_only` and `seat_only` stay).

use fs_kernel_interfaces::module::{Audience, AudienceFlags, HasAudience};

use crate::DeclaredCommand;

impl HasAudience for DeclaredCommand {
    fn audience(&self) -> Audience {
        Audience::from_flags(AudienceFlags {
            human_only: self.human_only,
            seat_only: self.seat_only,
        })
    }
}
