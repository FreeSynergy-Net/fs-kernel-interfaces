//! R3a: protected positions.
//!
//! Pattern: Specification (the position judges itself against its siblings).

use crate::agreements_v1::{Position, PositionId, PositionState, Role};

impl Position {
    /// A Reciprocal, Return or Security position is protected as soon as one position in its `for_positions` is
    /// `Fulfilled`. No machine (cascade, `cancel(id, None)`, `HoldLost`) ends it; only `Fulfilled` or the
    /// explicit partial cancellation of its receiver. Voluntary and Primary are never protected.
    #[must_use]
    pub fn is_protected(&self, all: &[Position]) -> bool {
        matches!(self.role, Role::Reciprocal | Role::Return | Role::Security)
            && self.for_positions.iter().any(|id| {
                all.iter()
                    .any(|p| p.id == *id && matches!(p.state, PositionState::Fulfilled { .. }))
            })
    }
}

/// The numbers of the `Active` positions that are not protected (R3a), in order: what a sweeping cancellation takes.
#[must_use]
pub fn unprotected_active(all: &[Position]) -> Vec<PositionId> {
    all.iter()
        .filter(|p| p.state == PositionState::Active && !p.is_protected(all))
        .map(|p| p.id)
        .collect()
}
