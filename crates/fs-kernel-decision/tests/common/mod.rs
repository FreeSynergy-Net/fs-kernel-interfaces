//! Shared test objects: one problem kind and one reason.

use fs_kernel_decision::{ProblemKind, ReasonCode, Status, Why};
use fs_kernel_registry::Keyed;
use fs_kernel_types::contract_name::CheckedName;

pub struct Forbidden;

impl Keyed for Forbidden {
    fn key(&self) -> &'static str {
        "forbidden"
    }
}

impl ProblemKind for Forbidden {
    fn status(&self) -> Status {
        Status::new(403).expect("a status")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Denied(pub &'static str);

impl Why for Denied {
    fn kind(&self) -> &'static dyn ProblemKind {
        &Forbidden
    }

    fn code(&self) -> ReasonCode {
        ReasonCode::parse(self.0).expect("a code")
    }
}
