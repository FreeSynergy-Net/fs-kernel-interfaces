//! The three refusals of a stage, so every engine adapter and every proxy answers alike.

use fs_interfaces::module::Refusal;

fn refusal(kind: &str, status: u16, detail: &str) -> Refusal {
    let mut no = Refusal::default();
    no.kind = kind.into();
    no.status = status;
    no.detail = detail.into();
    no
}

/// The engine has no builder for this node kind or field (`detail` names it). 501.
#[must_use]
pub fn unsupported(detail: &str) -> Refusal {
    refusal("unsupported", 501, detail)
}

/// A parent or node that is not on the stage (`detail` is its identity). 404.
#[must_use]
pub fn not_found(detail: &str) -> Refusal {
    refusal("not-found", 404, detail)
}

/// A field whose text cannot be read (`detail`: field and text), e.g. a `scene.place` without ten numbers. 422.
#[must_use]
pub fn invalid(detail: &str) -> Refusal {
    refusal("invalid", 422, detail)
}
