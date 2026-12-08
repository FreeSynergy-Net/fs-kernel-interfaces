//! D5 of the kit: what the problem kind of a no must be.

use std::pin::pin;
use std::task::{Context, Poll, Waker};

use fs_kernel_decision::kit::{self, Case, DecisionSuite, Fixture, Options, RuleId, run};
use fs_kernel_decision::{Decide, ProblemKind, Ready, ReasonCode, Ruling, Status, Why};
use fs_kernel_registry::Keyed;

fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("these rules are ready at once"),
    }
}

fn failed(report: &kit::Report) -> Vec<RuleId> {
    report.failures.iter().map(|f| f.rule).collect()
}

/// A problem kind with the status `.0` under the key `.1`.
struct Odd(u16, &'static str);

impl Keyed for Odd {
    fn key(&self) -> &'static str {
        self.1
    }
}

impl ProblemKind for Odd {
    fn status(&self) -> Status {
        Status::fixed(self.0)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct OddNo(usize);

const KINDS: [Odd; 6] = [
    Odd(400, "a"),
    Odd(499, "b"),
    Odd(503, "c"),
    Odd(500, "d"),
    Odd(502, "e"),
    Odd(403, ""),
];

impl Why for OddNo {
    fn kind(&self) -> &'static dyn ProblemKind {
        &KINDS[self.0]
    }

    fn code(&self) -> ReasonCode {
        ReasonCode::fixed("odd")
    }
}

struct Refuses(usize);

impl Decide<()> for Refuses {
    type Yes = ();
    type No = OddNo;

    fn decide(&self, (): &()) -> Ruling<(), OddNo> {
        Ruling::No(OddNo(self.0))
    }
}

struct OddBench(Ready<Refuses>, [Case<(), (), OddNo>; 1]);

impl Fixture for OddBench {
    type Given = ();
    type Yes = ();
    type No = OddNo;
    type Rule = Ready<Refuses>;

    fn rule(&self) -> &Self::Rule {
        &self.0
    }

    fn cases(&self) -> &[Case<(), (), OddNo>] {
        &self.1
    }

    fn unreadable(&self) -> Option<&()> {
        None
    }

    fn writes(&self) -> usize {
        0
    }
}

#[test]
fn a_no_needs_a_named_kind_with_a_status_of_a_refused_ask() {
    for (at, good) in [true, true, true, false, false, false]
        .into_iter()
        .enumerate()
    {
        let case = Case {
            given: (),
            promised: Ruling::No(OddNo(at)),
        };
        let mut bench = OddBench(Ready(Refuses(at)), [case]);
        // This rule only refuses and reads nothing: the two rows without an input are left out by name.
        let options = Options {
            skip: vec![kit::FAIL_CLOSED, kit::NOT_YET],
            ..Options::default()
        };
        let report = now(run(&DecisionSuite, &mut bench, &options));
        let expected: &[RuleId] = if good { &[] } else { &[kit::REASON] };
        assert_eq!(failed(&report), expected, "kind {at}");
    }
}
