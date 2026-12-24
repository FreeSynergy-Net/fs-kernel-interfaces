//! The operator family: the kit over operators that keep the standard and over operators that each break one row.
//!
//! Pattern: Mutant - one broken operator per row; red when a row stops noticing it.

use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};

use fs_kernel_decision::kit::{self, OperatorFixture, OperatorSuite, Options, Report, RuleId, run};
use fs_kernel_decision::{
    Answer, Distributor, Filter, Operator, OperatorKind, OperatorVersion, ROUTER_AMBIGUOUS,
    ReasonCode, Router, Ruling, Why,
};
use fs_kernel_types::contract_name::CheckedName;

#[derive(Clone, Copy, PartialEq)]
enum Flaw {
    None,
    Flaky,
    FirstOfTwo,
    DistributorWrites,
}

struct Sample {
    kind: OperatorKind,
    flaw: Flaw,
    turns: AtomicUsize,
    writes: AtomicUsize,
}

impl Operator for Sample {
    fn kind(&self) -> &OperatorKind {
        &self.kind
    }
    fn version(&self) -> OperatorVersion {
        OperatorVersion::new(1, 0, 0)
    }
}

impl Filter<u8> for Sample {
    fn judge(&self, given: &u8) -> Answer {
        let flip = self.flaw == Flaw::Flaky && self.turns.fetch_add(1, Ordering::Relaxed) % 2 == 1;
        match (given, flip) {
            (1, false) | (2, true) => Answer::Yes,
            (2, false) | (1, true) => Answer::No,
            _ => Answer::Open,
        }
    }
}

impl Router<u8> for Sample {
    type Output = u8;
    fn matches(&self, given: &u8) -> Vec<u8> {
        match given {
            1 => vec![10],
            9 => vec![10, 20],
            _ => vec![],
        }
    }
    fn route(&self, given: &u8) -> Result<u8, fs_kernel_decision::OperatorNo> {
        if self.flaw == Flaw::FirstOfTwo
            && let Some(first) = self.matches(given).first()
        {
            return Ok(*first);
        }
        let mut found = self.matches(given);
        match (found.pop(), found.is_empty()) {
            (Some(only), true) => Ok(only),
            (None, _) => Err(fs_kernel_decision::OperatorNo::new(
                self,
                fs_kernel_decision::ROUTER_NONE,
            )),
            (Some(_), false) => Err(fs_kernel_decision::OperatorNo::new(self, ROUTER_AMBIGUOUS)),
        }
    }
}

impl Distributor<u8> for Sample {
    type Recipient = u8;
    fn recipients(&self, given: &u8) -> Vec<u8> {
        if self.flaw == Flaw::DistributorWrites {
            self.writes.fetch_add(1, Ordering::Relaxed);
        }
        vec![*given, given.wrapping_add(1)]
    }
}

struct Bench {
    sample: Sample,
    givens: Vec<u8>,
    nine: u8,
}

impl OperatorFixture for Bench {
    type Given = u8;
    type Item = u8;
    fn filter(&self) -> &dyn Filter<u8> {
        &self.sample
    }
    fn router(&self) -> &dyn Router<u8, Output = u8> {
        &self.sample
    }
    fn distributor(&self) -> &dyn Distributor<u8, Recipient = u8> {
        &self.sample
    }
    fn givens(&self) -> &[u8] {
        &self.givens
    }
    fn ambiguous(&self) -> Option<&u8> {
        Some(&self.nine)
    }
    fn writes(&self) -> usize {
        self.sample.writes.load(Ordering::Relaxed)
    }
}

fn report(flaw: Flaw) -> Report {
    let mut bench = Bench {
        sample: Sample {
            kind: OperatorKind::parse("filter.sample").expect("a kind"),
            flaw,
            turns: AtomicUsize::new(0),
            writes: AtomicUsize::new(0),
        },
        givens: vec![1, 2, 3],
        nine: 9,
    };
    let options = Options::default();
    let mut run_it = std::pin::pin!(run(&OperatorSuite, &mut bench, &options));
    let waker = std::task::Waker::noop();
    match run_it
        .as_mut()
        .poll(&mut std::task::Context::from_waker(waker))
    {
        std::task::Poll::Ready(report) => report,
        std::task::Poll::Pending => panic!("these rows are ready at once"),
    }
}

fn failed(report: &Report) -> Vec<RuleId> {
    report.failures.iter().map(|f| f.rule).collect()
}

#[test]
fn operators_that_keep_the_standard_pass_every_row() {
    let report = report(Flaw::None);
    assert_eq!(failed(&report), []);
    assert_eq!(report.checked, 5);
}

#[test]
fn each_flaw_is_caught_by_its_row() {
    assert_eq!(
        failed(&report(Flaw::Flaky)),
        [kit::OPERATOR_PURE, kit::OPERATOR_THREE_VALUES]
    );
    assert_eq!(
        failed(&report(Flaw::FirstOfTwo)),
        [kit::OPERATOR_REFUSAL_NAMES, kit::OPERATOR_ROUTER_AMBIGUOUS]
    );
    assert_eq!(
        failed(&report(Flaw::DistributorWrites)),
        [kit::OPERATOR_PURE, kit::OPERATOR_DISTRIBUTOR_LIST]
    );
}

#[test]
fn a_filter_ruling_names_the_filter_and_open_is_never_a_yes() {
    let sample = Sample {
        kind: OperatorKind::parse("filter.sample").expect("a kind"),
        flaw: Flaw::None,
        turns: AtomicUsize::new(0),
        writes: AtomicUsize::new(0),
    };
    let code = ReasonCode::parse("sample.no").expect("a code");
    assert!(sample.ruling(&1, &code).is_yes());
    let Ruling::No(no) = sample.ruling(&2, &code) else {
        panic!("a no")
    };
    assert_eq!(no.by(), sample.kind());
    assert_eq!(no.code(), code);
    assert_eq!(sample.ruling(&3, &code), Ruling::Nothing);
}

#[test]
fn a_router_takes_exactly_one_output_never_the_first() {
    let sample = Sample {
        kind: OperatorKind::parse("router.sample").expect("a kind"),
        flaw: Flaw::None,
        turns: AtomicUsize::new(0),
        writes: AtomicUsize::new(0),
    };
    assert_eq!(sample.route(&1), Ok(10));
    assert_eq!(
        sample.route(&9).expect_err("two matches").code(),
        ROUTER_AMBIGUOUS
    );
    assert_eq!(
        sample.route(&5).expect_err("none").code(),
        fs_kernel_decision::ROUTER_NONE
    );
}
