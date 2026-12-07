//! Pattern: Factory Method - one named constructor per refusal of a stage.
//!
//! The three refusals of a stage, so every engine adapter and every proxy answers alike.

use fs_interfaces::module::Refusal;

/// The engine has no builder for this node kind or field (`detail` names it).
#[must_use]
pub fn unsupported(detail: &str) -> Refusal {
    Refusal::new("unsupported", 501, detail)
}

/// A parent or node that is not on the stage (`detail` is its identity).
#[must_use]
pub fn not_found(detail: &str) -> Refusal {
    Refusal::new("not-found", 404, detail)
}

/// A field whose text cannot be read (`detail`: field and text), e.g. a `scene.place` without ten numbers.
#[must_use]
pub fn invalid(detail: &str) -> Refusal {
    Refusal::new("invalid", 422, detail)
}
