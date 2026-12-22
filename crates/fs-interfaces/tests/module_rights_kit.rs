//! The conformance kit of the decision standard over the rights rules of the fake (`OwnerOnly`, package DC-5b).
#![cfg(feature = "fake")]

use std::future::Future;
use std::pin::pin;
use std::task::{Context as TaskCx, Poll, Waker};

use fs_kernel_interfaces::decision::kit::{Case, Fixture, NOT_YET, Options, ReadySuite, run};
use fs_kernel_interfaces::decision::{Ready, Ruling};
use fs_kernel_interfaces::module::fake::{CREATE, OwnerOnly, SET};
use fs_kernel_interfaces::module::{Actor, Allowed, Ask, Caller, Context, Denied, Verdict};
use fs_kernel_interfaces::owner::fake::person;
use fs_kernel_types::Utc;

const ALICE: &str = "urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01";
const BOB: &str = "urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e02";

fn cx(who: &str) -> Context {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    Context::from_connection(caller, Actor::Person, person(who))
}

fn now<F: Future>(future: F) -> F::Output {
    match pin!(future).poll(&mut TaskCx::from_waker(Waker::noop())) {
        Poll::Ready(out) => out,
        Poll::Pending => panic!("a test future waited"),
    }
}

fn case(given: Ask<'_>, promised: Verdict) -> Case<Ask<'_>, Allowed, Denied> {
    Case { given, promised }
}

struct Bench<'w> {
    rule: Ready<OwnerOnly>,
    cases: Vec<Case<Ask<'w>, Allowed, Denied>>,
    unreadable: Ask<'w>,
}

impl<'w> Fixture for Bench<'w> {
    type Given = Ask<'w>;
    type Yes = Allowed;
    type No = Denied;
    type Rule = Ready<OwnerOnly>;

    fn rule(&self) -> &Ready<OwnerOnly> {
        &self.rule
    }

    fn cases(&self) -> &[Case<Ask<'w>, Allowed, Denied>] {
        &self.cases
    }

    fn unreadable(&self) -> Option<&Ask<'w>> {
        Some(&self.unreadable)
    }

    fn writes(&self) -> usize {
        0
    }
}

#[test]
fn the_kit_holds_for_the_owner_only_rules() {
    let (alice, bob) = (cx(ALICE), cx(BOB));
    let at = Utc::from_millis(0);
    let rules = OwnerOnly::default().owning("note-1", person(ALICE));
    let mut bench = Bench {
        rule: Ready(rules),
        cases: vec![
            case(
                Ask::new(&bob, CREATE, None, at),
                Ruling::Yes(Allowed::new()),
            ),
            case(
                Ask::new(&alice, SET, Some("note-1"), at),
                Ruling::Yes(Allowed::new()),
            ),
            case(
                Ask::new(&bob, SET, Some("note-1"), at),
                Ruling::No(Denied::fixed("not-owner")),
            ),
        ],
        // A record that is not there cannot be read: never a yes.
        unreadable: Ask::new(&alice, SET, Some("note-9"), at),
    };
    // The owner rules never wait for a fact: the not-yet row has no input and is opted out here, in the test.
    let options = Options {
        skip: vec![NOT_YET],
        ..Options::default()
    };
    let report = now(run(&ReadySuite, &mut bench, &options));
    assert!(report.failures.is_empty(), "{:?}", report.failures);
}
