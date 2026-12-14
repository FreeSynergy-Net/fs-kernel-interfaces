//! The kinds of problem of a refusal of this crate.
//!
//! Pattern: Strategy in a Registry - one kind of problem, one object (here the three of this crate).

use fs_kernel_decision::{ProblemKind, Status};
use fs_kernel_registry::Keyed;

/// A license does not allow it.
pub(crate) struct Forbidden;

impl Keyed for Forbidden {
    fn key(&self) -> &'static str {
        "forbidden"
    }
}

impl ProblemKind for Forbidden {
    fn status(&self) -> Status {
        Status::fixed(403)
    }
}

/// Two licenses (or an export and its sources) do not fit together.
pub(crate) struct Conflicting;

impl Keyed for Conflicting {
    fn key(&self) -> &'static str {
        "conflict"
    }
}

impl ProblemKind for Conflicting {
    fn status(&self) -> Status {
        Status::fixed(409)
    }
}
