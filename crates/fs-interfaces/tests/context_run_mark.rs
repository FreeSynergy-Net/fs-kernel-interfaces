//! Kit rows RM1-RM6: the run mark is written by the door only, keep-first, and never widens.
#![cfg(feature = "fake")]

use fs_kernel_interfaces::module::{Actor, Caller, Connection, Context, RunMark};
use fs_kernel_interfaces::object::{CheckedName, KindName, Object, ObjectRef, ProfileRef};
use fs_kernel_interfaces::owner::fake::person;

const A: &str = "urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01";
const B: &str = "urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e02";

fn context() -> Context {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    Context::from_connection(caller, Actor::Person, person(A))
}

fn mark(run: &str, starter: &str) -> RunMark {
    RunMark::new(
        ObjectRef::new(KindName::parse("Run").expect("a kind"), run),
        person(starter),
    )
}

fn seat() -> Context {
    context()
        .in_run(ProfileRef::named("sealed").expect("a name"))
        .with_run_mark(mark("run-1", A))
}

#[test]
fn rm1_a_run_seat_carries_the_mark() {
    let seat = seat();
    let got = seat.run_mark().expect("a mark");
    assert_eq!(got.run().id(), "run-1");
    assert_eq!(got.starter(), &person(A));
}

#[test]
fn rm2_a_person_outside_a_run_has_none() {
    assert!(context().run_mark().is_none());
}

#[test]
fn rm3_a_clone_keeps_it() {
    assert_eq!(seat().clone().run_mark(), seat().run_mark());
}

#[test]
fn rm4_a_second_mark_cannot_replace_it() {
    let again = seat().with_run_mark(mark("run-2", B));
    assert_eq!(again.run_mark(), Some(&mark("run-1", A)));
}

#[test]
fn rm5_a_context_with_a_mark_gets_no_reconnected_copy() {
    let own = Connection::new();
    assert!(seat().reconnected(&own).is_none());
    // Even a person's context that carries only a mark (no run profile) gets none.
    let marked = context().with_run_mark(mark("run-1", A));
    assert!(marked.reconnected(&own).is_none());
    assert!(context().reconnected(&own).is_some());
}

#[test]
fn rm6_the_mark_does_not_change_who_acts() {
    let seat = seat();
    assert_eq!(seat.person(), &person(A));
    assert!(!seat.in_person());
    assert!(seat.in_a_run());
}
