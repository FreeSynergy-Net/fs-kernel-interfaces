//! The kit over rules that keep the standard and over rules that each break one row.

mod common;

use std::pin::pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Waker};

use common::Denied;
use fs_kernel_decision::kit::{
    self, Case, Fixture, KitCode, Options, ReadySuite, Report, RuleId, run,
};
use fs_kernel_decision::{Decide, Needed, Pending, Ready, Ruling};
use fs_kernel_types::coded::ErrorCode;

/// The input of the sample rule: what its facts say.
#[derive(Clone, Copy, Debug)]
enum Facts {
    Good,
    Bad,
    NotMine,
    Early,
    Unreadable,
}

/// The one way the sample rule is broken, if any.
#[derive(Clone, Copy, PartialEq)]
enum Flaw {
    None,
    Flaky,
    Lies,
    OpensBlind,
    Writes,
    SilentWhenEarly,
}

struct Gate<'c> {
    flaw: Flaw,
    asked: &'c AtomicUsize,
    written: &'c AtomicUsize,
}

fn waiting() -> Ruling<u8, Denied> {
    Ruling::NotYet(Pending::missing(Needed::unreadable()))
}

impl Decide<Facts> for Gate<'_> {
    type Yes = u8;
    type No = Denied;

    fn decide(&self, facts: &Facts) -> Ruling<u8, Denied> {
        let turn = self.asked.fetch_add(1, Ordering::Relaxed);
        if self.flaw == Flaw::Writes {
            self.written.fetch_add(1, Ordering::Relaxed);
        }
        match facts {
            Facts::Good if self.flaw == Flaw::Flaky && turn % 2 == 1 => Ruling::Yes(2),
            Facts::Good if self.flaw == Flaw::Lies => Ruling::Yes(9),
            Facts::Good => Ruling::Yes(1),
            Facts::Bad => Ruling::No(Denied("not-owner")),
            Facts::NotMine => Ruling::Nothing,
            Facts::Early if self.flaw == Flaw::SilentWhenEarly => Ruling::Nothing,
            Facts::Unreadable if self.flaw == Flaw::OpensBlind => Ruling::Yes(1),
            Facts::Early | Facts::Unreadable => waiting(),
        }
    }
}

struct Bench<'c> {
    rule: Ready<Gate<'c>>,
    cases: Vec<Case<Facts, u8, Denied>>,
    unreadable: Option<Facts>,
}

impl<'c> Fixture for Bench<'c> {
    type Given = Facts;
    type Yes = u8;
    type No = Denied;
    type Rule = Ready<Gate<'c>>;

    fn rule(&self) -> &Self::Rule {
        &self.rule
    }

    fn cases(&self) -> &[Case<Facts, u8, Denied>] {
        &self.cases
    }

    fn unreadable(&self) -> Option<&Facts> {
        self.unreadable.as_ref()
    }

    fn writes(&self) -> usize {
        self.rule.0.written.load(Ordering::Relaxed)
    }
}

fn case(given: Facts, promised: Ruling<u8, Denied>) -> Case<Facts, u8, Denied> {
    Case { given, promised }
}

fn all_cases() -> Vec<Case<Facts, u8, Denied>> {
    vec![
        case(Facts::Good, Ruling::Yes(1)),
        case(Facts::Bad, Ruling::No(Denied("not-owner"))),
        case(Facts::NotMine, Ruling::Nothing),
        case(Facts::Early, waiting()),
    ]
}

fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("these rules are ready at once"),
    }
}

/// Runs the synchronous suite over the sample rule with `flaw`, after `change` has been at the fixture.
fn report(flaw: Flaw, change: impl FnOnce(&mut Bench<'_>)) -> Report {
    report_under(&Options::default(), flaw, change)
}

/// [`report`] with the switches `options`.
fn report_under(options: &Options, flaw: Flaw, change: impl FnOnce(&mut Bench<'_>)) -> Report {
    let (asked, written) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let mut bench = Bench {
        rule: Ready(Gate {
            flaw,
            asked: &asked,
            written: &written,
        }),
        cases: all_cases(),
        unreadable: Some(Facts::Unreadable),
    };
    change(&mut bench);
    now(run(&ReadySuite, &mut bench, options))
}

fn failed(report: &Report) -> Vec<RuleId> {
    report.failures.iter().map(|f| f.rule).collect()
}

#[test]
fn a_rule_that_keeps_the_standard_passes_every_row() {
    let report = report(Flaw::None, |_| {});
    assert_eq!(failed(&report), []);
    assert_eq!(report.skipped.len(), 0);
    assert_eq!(report.checked, 11);
}

#[test]
fn each_flaw_is_caught_by_its_row() {
    let cases = [
        (Flaw::Flaky, vec![kit::DETERMINISTIC, kit::READY]),
        (Flaw::Lies, vec![kit::PROMISED]),
        (Flaw::OpensBlind, vec![kit::FAIL_CLOSED]),
        (Flaw::Writes, vec![kit::QUERY_ONLY]),
        (Flaw::SilentWhenEarly, vec![kit::PROMISED, kit::NOT_YET]),
    ];
    for (flaw, rows) in cases {
        assert_eq!(failed(&report(flaw, |_| {})), rows);
    }
}

#[test]
fn a_fixture_without_samples_is_not_conformant() {
    let report = report(Flaw::None, |bench| bench.cases.clear());
    assert_eq!(failed(&report), [kit::PROMISED, kit::REASON, kit::NOT_YET]);
    assert_eq!(report.failures[0].code.name, KitCode::NoSamples.as_str());
}

/// One yes and no unreadable input: nothing for D3, D5 and D9.
fn bare(bench: &mut Bench<'_>) {
    bench.cases.truncate(1);
    bench.unreadable = None;
}

const NEEDING: [RuleId; 3] = [kit::FAIL_CLOSED, kit::REASON, kit::NOT_YET];

#[test]
fn what_the_fixture_does_not_have_is_a_failure() {
    let report = report(Flaw::None, bare);
    assert_eq!(failed(&report), NEEDING);
    assert!(
        report
            .failures
            .iter()
            .all(|f| f.code.name == "capability-missing")
    );
    assert_eq!(report.skipped.len(), 0);
}

#[test]
fn a_partial_run_lists_it_as_skipped_not_passed() {
    let partial = Options {
        partial: true,
        ..Options::default()
    };
    let report = report_under(&partial, Flaw::None, bare);
    assert_eq!(failed(&report), []);
    let skipped: Vec<RuleId> = report.skipped.iter().map(|s| s.rule).collect();
    assert_eq!(skipped, NEEDING);
    assert_eq!(report.checked, 8);
}

#[test]
fn a_rule_that_opens_blind_cannot_hide_by_leaving_out_the_unreadable_input() {
    let report = report(Flaw::OpensBlind, |bench| bench.unreadable = None);
    assert_eq!(failed(&report), [kit::FAIL_CLOSED]);
}

#[test]
fn the_codes_are_listed_once_each() {
    let mut names: Vec<&str> = KitCode::ALL.iter().map(|code| code.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 16);
}
