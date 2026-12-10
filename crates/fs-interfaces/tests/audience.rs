//! The audience answers exactly what the flag `human_only` answered, for every sort of sender.
#![cfg(feature = "fake")]

use fs_interfaces::decision::{Decide, Ruling, Why};
use fs_interfaces::module::{
    Actor, Audience, Caller, CommandFacts, Context, Declaration, HasAudience,
};
use fs_interfaces::object::{CheckedName, CommandKey, KindName, ProfileRef};
use fs_interfaces::owner::fake::person;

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

/// Name, sender, and whether a person acts there themselves.
fn senders() -> Vec<(&'static str, Context, bool)> {
    let run = || ProfileRef::named("sealed").expect("a name");
    vec![
        ("person", context(Actor::Person), true),
        ("bot", context(Actor::Bot), false),
        ("person's run", context(Actor::Person).in_run(run()), false),
        ("bot's run", context(Actor::Bot).in_run(run()), false),
    ]
}

#[test]
fn the_audience_of_a_declaration_is_the_flag() {
    let open = facts("a.b");
    assert_eq!(open.audience(), Audience::anyone());
    assert_eq!(
        open.for_people_only().audience(),
        Audience::people_in_person()
    );
}

#[test]
fn only_a_person_in_person_passes_people_only_and_the_door_says_the_same() {
    let facts = vec![facts("a.open"), facts("a.mine").for_people_only()];
    let declared = Declaration::of(facts).expect("a declaration");
    for (name, sender, in_person) in senders() {
        assert!(
            Audience::anyone().decide(&sender).granted().is_some(),
            "{name}"
        );
        let ruled = Audience::people_in_person().decide(&sender);
        assert_eq!(ruled.granted().is_some(), in_person, "{name}");
        assert!(declared.admit("a.open", &sender).is_ok(), "{name}");
        assert_eq!(
            declared.admit("a.mine", &sender).is_ok(),
            in_person,
            "{name}"
        );
    }
}

#[test]
fn a_no_is_forbidden_with_the_known_code() {
    let (_, bot, _) = senders().remove(1);
    let Ruling::No(why) = Audience::people_in_person().decide(&bot) else {
        panic!("a bot is not a person");
    };
    assert_eq!(why.kind().status().code(), 403);
    assert_eq!(why.code().to_string(), "human-only");
}
