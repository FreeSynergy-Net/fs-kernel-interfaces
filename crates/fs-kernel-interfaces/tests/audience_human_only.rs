//! Kit rows HO1-HO7: the audience `people_in_person` (the audience of every `human_only` command) refuses an AI seat on a
//! person's connection, whatever the actor says.
#![cfg(feature = "fake")]

use fs_kernel_interfaces::decision::Decide;
use fs_kernel_interfaces::module::{
    Actor, Audience, Caller, CommandFacts, Context, Declaration, Initiator, RunMark,
};
use fs_kernel_interfaces::object::{CheckedName as _, CommandKey, KindName, ObjectRef};
use fs_kernel_interfaces::owner::fake::person;

fn context(actor: Actor) -> Context {
    let caller = Caller::Connection(fs_kernel_os::link::Caller::made_up("1000", None));
    Context::from_connection(
        caller,
        actor,
        person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01"),
    )
}

fn passes(sender: &Context) -> bool {
    Audience::people_in_person()
        .decide(sender)
        .granted()
        .is_some()
}

#[test]
fn ho1_a_person_in_person_passes() {
    assert!(passes(&context(Actor::Person)));
}

#[test]
fn ho2_an_ai_seat_on_a_persons_connection_is_refused() {
    assert!(!passes(&context(Actor::Person).as_ai()));
}

#[test]
fn ho3_a_stamp_other_than_person_is_refused() {
    assert!(!passes(
        &context(Actor::Person).started_by(Initiator::Unknown)
    ));
    assert!(!passes(
        &context(Actor::Person).started_by(Initiator::Module)
    ));
}

#[test]
fn ho4_a_bot_stays_refused() {
    assert!(!passes(&context(Actor::Bot)));
    assert!(!passes(&context(Actor::Bot).as_ai()));
}

const HUMAN_ONLY: (u16, &str) = (403, "human-only");

fn declaration() -> Declaration {
    Declaration::of(vec![
        CommandFacts::new(
            CommandKey::parse("note.purge").expect("a command key"),
            KindName::parse("Note").expect("a kind name"),
            "Delete",
        )
        .for_people_only(),
    ])
    .expect("complete")
}

#[test]
fn ho5_an_ai_seat_is_refused_with_the_human_only_code_also_through_admit() {
    let ai = context(Actor::Person).as_ai();
    assert!(!passes(&ai));
    let admitted = declaration()
        .admit("note.purge", &ai)
        .expect_err("an AI seat");
    assert_eq!((admitted.status().code(), admitted.detail()), HUMAN_ONLY);
}

#[test]
fn ho6_a_context_with_a_run_mark_is_refused() {
    let mark = RunMark::new(
        ObjectRef::new(KindName::parse("Run").expect("a kind"), "run-1"),
        person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01"),
    );
    let marked = context(Actor::Person).with_run_mark(mark);
    assert!(!passes(&marked));
    assert!(declaration().admit("note.purge", &marked).is_err());
}

#[test]
fn ho7_a_plain_person_passes_admit() {
    assert!(
        declaration()
            .admit("note.purge", &context(Actor::Person))
            .is_ok()
    );
}
