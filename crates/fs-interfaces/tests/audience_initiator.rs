//! Kit rows IA1-IA10: the audience `not_ai` answers by the initiator the door stamped, and nothing else.
#![cfg(feature = "fake")]

use fs_kernel_interfaces::decision::{Decide, Ruling, Why};
use fs_kernel_interfaces::module::{
    Actor, Audience, Caller, CommandFacts, Context, Declaration, HasAudience, Initiator,
    ModuleSeat, ProviderName,
};
use fs_kernel_interfaces::object::{CheckedName, CommandKey, KindName, ProfileRef};
use fs_kernel_interfaces::owner::fake::person;

fn facts(key: &str) -> CommandFacts {
    CommandFacts::new(
        CommandKey::parse(key).expect("a command key"),
        KindName::parse("A").expect("a kind name"),
        "Update",
    )
}

fn context(actor: Actor) -> Context {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    Context::from_connection(
        caller,
        actor,
        person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01"),
    )
}

fn run() -> ProfileRef {
    ProfileRef::named("sealed").expect("a name")
}

fn passes(sender: &Context) -> bool {
    Audience::not_ai().decide(sender).granted().is_some()
}

#[test]
fn ia1_a_person_in_person_passes() {
    assert!(passes(&context(Actor::Person)));
}

#[test]
fn ia2_a_plain_bot_is_refused() {
    assert!(!passes(&context(Actor::Bot)));
}

#[test]
fn ia3_an_ai_seat_is_refused_whatever_the_actor_says() {
    assert!(!passes(&context(Actor::Bot).as_ai()));
    assert!(!passes(&context(Actor::Person).as_ai()));
}

#[test]
fn ia4_a_run_a_person_started_passes() {
    let seat = context(Actor::Bot)
        .in_run(run())
        .started_by(Initiator::Person);
    assert!(passes(&seat));
}

#[test]
fn ia5_a_run_an_ai_started_is_refused() {
    let seat = context(Actor::Person)
        .in_run(run())
        .started_by(Initiator::Ai);
    assert!(!passes(&seat));
}

#[test]
fn ia6_a_run_nobody_stamped_and_an_unknown_one_fail_closed() {
    assert!(!passes(&context(Actor::Person).in_run(run())));
    let unknown = context(Actor::Person)
        .in_run(run())
        .started_by(Initiator::Unknown);
    assert!(!passes(&unknown));
    assert_eq!(unknown.initiator(), Initiator::Unknown);
}

#[test]
fn ia7_the_first_stamp_wins_both_ways() {
    let first_person = context(Actor::Person)
        .started_by(Initiator::Person)
        .started_by(Initiator::Ai)
        .as_ai();
    assert_eq!(first_person.initiator(), Initiator::Person);
    let first_ai = context(Actor::Person).as_ai().started_by(Initiator::Person);
    assert_eq!(first_ai.initiator(), Initiator::Ai);
    assert!(!passes(&first_ai));
}

#[test]
fn ia8_human_only_still_refuses_a_run_a_person_started() {
    let seat = context(Actor::Person)
        .in_run(run())
        .started_by(Initiator::Person);
    assert!(
        Audience::people_in_person()
            .decide(&seat)
            .granted()
            .is_none()
    );
    assert!(passes(&seat));
}

#[test]
fn ia9_a_module_seat_is_refused_and_the_refusal_says_why() {
    let provider = ProviderName::parse("groups").expect("a provider name");
    let module = ModuleSeat::verified_by_door(provider).expect("a seat");
    let seat = context(Actor::Bot).as_module_seat(module);
    assert_eq!(seat.initiator(), Initiator::Module);
    match Audience::not_ai().decide(&seat) {
        Ruling::No(why) => {
            assert_eq!(why.code().to_string(), "ai-not-allowed");
            assert_eq!(why.kind().status().code(), 403);
        }
        other => panic!("a module seat passed not_ai: {other:?}"),
    }
}

#[test]
fn ia10_the_declaration_says_it_and_refuses_the_redundant_pairs() {
    let open = facts("a.b");
    assert_eq!(open.clone().audience(), Audience::anyone());
    assert_eq!(open.clone().not_for_ai().audience(), Audience::not_ai());
    // The narrower audience wins when it is the one set (the pair itself is refused below).
    assert_eq!(
        open.clone().for_people_only().not_for_ai().audience(),
        Audience::people_in_person()
    );
    assert!(Declaration::of(vec![facts("a.c").not_for_ai()]).is_ok());
    for bad in [
        facts("a.d").not_for_ai().for_people_only(),
        facts("a.e").not_for_ai().for_module_seats_only(),
    ] {
        assert!(Declaration::of(vec![bad]).is_err());
    }
}

#[test]
fn ia11_a_read_word_barred_for_ai_refuses_an_ai_seat_and_passes_a_person() {
    // A personal kind stays closed to an AI seat through its read words, whatever any allow list says.
    let list = facts("a.list").not_for_ai().reading("list");
    assert!(Declaration::of(vec![list.clone()]).is_ok());
    assert_eq!(list.audience(), Audience::not_ai());
    assert!(passes(&context(Actor::Person)));
    let ai = context(Actor::Bot).as_ai();
    assert!(!passes(&ai));
}
