//! The lists of rows.
//!
//! Pattern: Abstract Factory - a suite makes its rows; the frame never knows the standard.

use fs_kernel_types_conformance::{Rule, Suite, SuiteId};

use super::Fixture;
use super::laws::{Keeping, Kleene, Silence, Table};
use super::ready_row::ReadyAsRule;
use super::rows::{Deterministic, FailClosed, NotYetReached, Promised, QueryOnly, Reason};
use crate::{Decide, Ready};

/// The rows D1 to D10, for every rule.
#[derive(Clone, Copy, Debug)]
pub struct DecisionSuite;

impl<F: Fixture> Suite<F> for DecisionSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("decision")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        vec![
            Box::new(Deterministic),
            Box::new(Promised),
            Box::new(FailClosed),
            Box::new(QueryOnly),
            Box::new(Reason),
            Box::new(Table),
            Box::new(Kleene),
            Box::new(Silence),
            Box::new(NotYetReached),
            Box::new(Keeping),
        ]
    }
}

/// [`DecisionSuite`] and the law of [`Ready`], for a synchronous rule.
#[derive(Clone, Copy, Debug)]
pub struct ReadySuite;

impl<F, D> Suite<F> for ReadySuite
where
    F: Fixture<Rule = Ready<D>>,
    D: Decide<F::Given, Yes = F::Yes, No = F::No>,
{
    fn id(&self) -> SuiteId {
        SuiteId::new("decision-ready")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        let mut rows = Suite::<F>::rules(&DecisionSuite);
        rows.push(Box::new(ReadyAsRule));
        rows
    }
}
