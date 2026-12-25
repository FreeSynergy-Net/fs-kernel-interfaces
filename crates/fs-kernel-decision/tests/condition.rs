//! The condition, the sealed check and the check rows C1 to C4.
//!
//! Pattern: Mutant - a fixture that swaps one check is red on the row that notices it.

use std::task::{Context, Poll, Waker};

use fs_kernel_decision::kit::{self, CheckFixture, CheckSuite, Options, Report, RuleId, run};
use fs_kernel_decision::{BuiltIn, Check, Condition};

/// A fixed condition: it holds for even numbers and says no for odd ones.
struct Even;
impl Condition<u8> for Even {
    fn holds(&self, object: &u8) -> Option<bool> {
        Some(object.is_multiple_of(2))
    }
}

/// A condition that is always null.
struct Unknown;
impl Condition<u8> for Unknown {
    fn holds(&self, _: &u8) -> Option<bool> {
        None
    }
}

/// A condition that holds only for 0 and is null for 255.
struct Zero;
impl Condition<u8> for Zero {
    fn holds(&self, object: &u8) -> Option<bool> {
        (*object != 255).then_some(*object == 0)
    }
}

static EVEN: Even = Even;
static UNKNOWN: Unknown = Unknown;

struct EvenKind;
impl BuiltIn<u8> for EvenKind {
    fn condition() -> &'static (dyn Condition<u8> + Sync) {
        &EVEN
    }
}

struct UnknownKind;
impl BuiltIn<u8> for UnknownKind {
    fn condition() -> &'static (dyn Condition<u8> + Sync) {
        &UNKNOWN
    }
}

struct ZeroKind;
impl BuiltIn<u8> for ZeroKind {
    fn condition() -> &'static (dyn Condition<u8> + Sync) {
        static ZERO: Zero = Zero;
        &ZERO
    }
}

#[test]
fn a_condition_answers_yes_no_or_null() {
    assert_eq!(Even.holds(&2), Some(true));
    assert_eq!(Even.holds(&3), Some(false));
    assert_eq!(Unknown.holds(&3), None);
    assert_eq!(Zero.holds(&255), None);
}

#[test]
fn a_condition_works_through_a_trait_object() {
    let all: [&dyn Condition<u8>; 2] = [&Even, &Unknown];
    assert_eq!(all.map(|c| c.holds(&4)), [Some(true), None]);
}

#[test]
fn make_passes_only_on_some_true() {
    let check = Check::<u8>::of::<ZeroKind>();
    assert!(check.make(&0).is_ok());
    let no = check.make(&7).expect_err("some(false) refuses");
    assert!(!no.was_null());
    let null = check.make(&255).expect_err("null refuses");
    assert!(null.was_null());
}

struct Bench {
    holding: Check<u8>,
    failing: Check<u8>,
    null: Check<u8>,
}

impl CheckFixture for Bench {
    type Object = u8;
    fn holding(&self) -> &Check<u8> {
        &self.holding
    }
    fn failing(&self) -> &Check<u8> {
        &self.failing
    }
    fn null(&self) -> &Check<u8> {
        &self.null
    }
    fn object(&self) -> &u8 {
        &2
    }
}

fn report(mut bench: Bench) -> Report {
    let options = Options::default();
    let mut run_it = std::pin::pin!(run(&CheckSuite, &mut bench, &options));
    match run_it
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(report) => report,
        Poll::Pending => panic!("these rows are ready at once"),
    }
}

fn failed(report: &Report) -> Vec<RuleId> {
    report.failures.iter().map(|f| f.rule).collect()
}

fn bench(holding: Check<u8>, failing: Check<u8>, null: Check<u8>) -> Bench {
    Bench {
        holding,
        failing,
        null,
    }
}

fn odd_check() -> Check<u8> {
    struct Odd;
    impl BuiltIn<u8> for Odd {
        fn condition() -> &'static (dyn Condition<u8> + Sync) {
            struct Not;
            impl Condition<u8> for Not {
                fn holds(&self, object: &u8) -> Option<bool> {
                    Some(!object.is_multiple_of(2))
                }
            }
            static NOT: Not = Not;
            &NOT
        }
    }
    Check::of::<Odd>()
}

#[test]
fn checks_that_keep_the_rules_pass_every_row() {
    let report = report(bench(
        Check::of::<EvenKind>(),
        odd_check(),
        Check::of::<UnknownKind>(),
    ));
    assert_eq!(failed(&report), []);
    assert_eq!(report.checked, 4);
}

#[test]
fn each_swapped_check_is_caught_by_its_row() {
    // The "holding" check refuses: C1.
    let holding = report(bench(odd_check(), odd_check(), Check::of::<UnknownKind>()));
    assert_eq!(failed(&holding), [kit::CHECK_PASSES]);
    // The "failing" check lets the object through: C2.
    let failing = report(bench(
        Check::of::<EvenKind>(),
        Check::of::<EvenKind>(),
        Check::of::<UnknownKind>(),
    ));
    assert_eq!(failed(&failing), [kit::CHECK_REFUSES_NO]);
    // The "null" check lets the object through: C3.
    let null = report(bench(
        Check::of::<EvenKind>(),
        odd_check(),
        Check::of::<EvenKind>(),
    ));
    assert_eq!(failed(&null), [kit::CHECK_REFUSES_NULL]);
}
