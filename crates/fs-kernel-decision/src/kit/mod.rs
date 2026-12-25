//! The conformance kit of the decision standard: ONE suite for the trait, run by every implementor.
//!
//! An implementor writes a [`Fixture`] (its rule, sample inputs with the ruling it promises for each) and runs
//! [`DecisionSuite`] with [`run`]; a synchronous rule is given as [`Ready(rule)`](crate::Ready) and runs
//! [`ReadySuite`]. The rows:
//!
//! | row | id | holds when |
//! |---|---|---|
//! | D1 | [`DETERMINISTIC`] | the same input gives the same ruling twice |
//! | D2 | [`PROMISED`] | there is a sample, and every promised ruling holds |
//! | D3 | [`FAIL_CLOSED`] | the input whose facts cannot be read never gives a yes |
//! | D4 | [`QUERY_ONLY`] | asking writes nothing |
//! | D5 | [`REASON`] | every no has a named problem kind with a status of 400 to 499, or 503 |
//! | D6 | [`LAW_TABLE`] | `All`, `Any`, `Both` and `Not` answer the tables of the standard |
//! | D7 | [`LAW_KLEENE`] | `and`, `or`, `not` project onto the logic of [`Answer`](crate::Answer) for every pair |
//! | D8 | [`LAW_SILENCE`] | only `FirstSays` passes silence on; empty lists are refused |
//! | D9 | [`NOT_YET`] | an input promised as not-yet is answered with a not-yet that names what to wait on |
//! | D10 | [`LAW_KEEPING`] | `and_keeping` keeps every reason of two no, in order; every other pair is as `and` |
//! | A1 | [`READY`] | `Ready(rule)` gives the ruling of `rule` (only [`ReadySuite`]) |
//!
//! The rows of the answer to a request ([`RequestSuite`], fixture [`RequestFixture`]): R1 [`SAID_NEVER_EMPTY`], R2
//! [`CODE_IS_DOTTED`], R3 [`ASK_CARRIES_CONFIRM`].
//!
//! The rows of the operator family ([`OperatorSuite`], fixture [`OperatorFixture`]): O1 [`OPERATOR_PURE`], O2
//! [`OPERATOR_THREE_VALUES`], O3 [`OPERATOR_REFUSAL_NAMES`], O4 [`OPERATOR_ROUTER_AMBIGUOUS`], O5 [`OPERATOR_DISTRIBUTOR_LIST`].
//!
//! The rows of the check ([`CheckSuite`], fixture [`CheckFixture`]): C1 [`CHECK_PASSES`], C2 [`CHECK_REFUSES_NO`], C3
//! [`CHECK_REFUSES_NULL`], C4 [`CHECK_SEALED`] (the condition is fixed: the same answer twice; that no constructor takes data is
//! a compile-fail doc test of [`Check`](crate::Check)).
//!
//! In the laws a nothing is "no say" and never a yes: without a no, an AND with a silent part is nothing; an OR with a
//! silent part and no yes is not-yet if a part still waits, else nothing - never no.
//!
//! The laws D6 to D8 and D10 replay the answers of the implementor's own samples, plus a nothing and a not-yet; a yes or a no
//! the rule never gives is not in its table (the crate runs them with all four).
//!
//! D3, D5 and D9 need an input of their kind. A missing one is a failure (`capability-missing`) unless the run is
//! partial ([`Options::partial`], then listed as skipped, never passed) or names the row in [`Options::skip`]: the
//! opt-out stands in the implementor's test.
//!
//! Pattern: Template Method (the frame of `fs-kernel-types-conformance` runs a fixed list) with one Strategy object per row. It
//! follows the ROWS, not semver: a new row is meant to break every fixture. Test equipment: feature `kit`.

mod check_fixture;
mod check_rows;
mod code;
mod fixture;
mod laws;
mod operator_fixture;
mod operator_rows;
mod ready_row;
mod replay;
mod request;
mod rows;
mod suite;

pub use check_fixture::CheckFixture;
pub use check_rows::{
    CHECK_PASSES, CHECK_REFUSES_NO, CHECK_REFUSES_NULL, CHECK_SEALED, CheckSuite,
};
pub use code::KitCode;
pub use fixture::{Case, Fixture};
pub use fs_kernel_types_conformance::{Need, Options, Report, RuleId, run};
pub use laws::{LAW_KEEPING, LAW_KLEENE, LAW_SILENCE, LAW_TABLE};
pub use operator_fixture::OperatorFixture;
pub use operator_rows::{
    OPERATOR_DISTRIBUTOR_LIST, OPERATOR_PURE, OPERATOR_REFUSAL_NAMES, OPERATOR_ROUTER_AMBIGUOUS,
    OPERATOR_THREE_VALUES, OperatorSuite,
};
pub use ready_row::READY;
pub use request::{
    ASK_CARRIES_CONFIRM, CODE_IS_DOTTED, RequestFixture, RequestSuite, SAID_NEVER_EMPTY,
};
pub use rows::{DETERMINISTIC, FAIL_CLOSED, NOT_YET, PROMISED, QUERY_ONLY, REASON};
pub use suite::{DecisionSuite, ReadySuite};
