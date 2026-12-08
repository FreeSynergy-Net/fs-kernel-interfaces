//! Pattern: Factory Method - one named constructor per refusal of a stage.
//!
//! The refusals of a stage, so every engine adapter and every proxy answers alike.

use fs_interfaces::module::Refusal;

/// The engine has no builder for this node kind or field (`detail` names it).
#[must_use]
pub fn unsupported(detail: &str) -> Refusal {
    Refusal::of("unsupported", 501, detail)
}

/// A parent or node that is not on the stage (`detail` is its identity).
#[must_use]
pub fn not_found(detail: &str) -> Refusal {
    Refusal::of("not-found", 404, detail)
}

/// A field whose text cannot be read (`detail`: field and text), e.g. a `scene.place` without ten numbers.
#[must_use]
pub fn invalid(detail: &str) -> Refusal {
    Refusal::of("invalid", 422, detail)
}

/// The engine cannot be reached: the line or the engine process is gone (`detail` says what was seen). Answered by a proxy; its
/// next `frame` answers `Lost`.
#[must_use]
pub fn unavailable(detail: &str) -> Refusal {
    Refusal::of("unavailable", 503, detail)
}

/// The tree or the changes are over a limit of the way to the engine (`detail` names the limit). A proxy checks this before it
/// sends; nothing was changed.
#[must_use]
pub fn too_large(detail: &str) -> Refusal {
    Refusal::of("too-large", 413, detail)
}
