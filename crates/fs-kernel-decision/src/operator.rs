//! The parent of the operator family and the refusal every child gives.
//!
//! Pattern: Layer Supertype - one parent trait; every child (filter, transformer, router, distributor, aggregator) extends it.

use fs_kernel_registry::Keyed;

use crate::{OperatorKind, OperatorVersion, ProblemKind, ReasonCode, Status, Why};

/// Pattern: Layer Supertype - an operator is a GATE: a fixed position on ONE level, neither upper nor lower. Information goes in and
/// is then changed (transform), held for a short time (aggregate), destroyed, or passed on; in every way something goes in and
/// something, or nothing, comes out. A gate never moves information to another level: the WORKFLOW is the bus that carries
/// information between levels, upward. All five kinds below are operators.
///
/// An operator takes inputs, applies a condition and gives an output. It is PURE: the same input
/// (and the same time and state, which are inputs too) gives the same answer, and asking writes nothing. It has a stable
/// [`kind`](Self::kind) and a [`version`](Self::version), and when it refuses, it names itself (`OperatorNo::by`) and a code.
///
/// Children: [`Filter`](crate::Filter), [`Transformer`](crate::Transformer), [`Router`](crate::Router),
/// [`Distributor`](crate::Distributor), [`Aggregator`](crate::Aggregator). The security child, the guard, lives in `fs-kernel-guard-contract`.
pub trait Operator: Send + Sync {
    /// The stable kind of this operator.
    fn kind(&self) -> &OperatorKind;

    /// The version of the kind.
    fn version(&self) -> OperatorVersion;
}

/// The kind of problem of an operator that says no (403).
struct Forbidden;

impl Keyed for Forbidden {
    fn key(&self) -> &'static str {
        "forbidden"
    }
}

impl ProblemKind for Forbidden {
    fn status(&self) -> Status {
        const STATUS: Status = Status::fixed(403);
        STATUS
    }
}

/// Pattern: Result Object - the no of an operator: WHO said no (`by`, the kind of the operator) and a stable code. Never a
/// sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatorNo {
    by: OperatorKind,
    code: ReasonCode,
}

impl OperatorNo {
    /// A no from the operator `by` with `code`.
    #[must_use]
    pub fn new<O: Operator + ?Sized>(by: &O, code: ReasonCode) -> Self {
        Self {
            by: by.kind().clone(),
            code,
        }
    }

    /// The kind of the operator that said no.
    #[must_use]
    pub fn by(&self) -> &OperatorKind {
        &self.by
    }
}

impl Why for OperatorNo {
    fn kind(&self) -> &'static dyn ProblemKind {
        &Forbidden
    }

    fn code(&self) -> ReasonCode {
        self.code.clone()
    }
}
