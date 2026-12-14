//! The audience answers exactly what the flag `human_only` answered, for every sort of sender.
#![cfg(feature = "fake")]

use fs_kernel_interfaces::decision::{Decide, Ruling, Why};
use fs_kernel_interfaces::module::{
    Actor, Audience, AudienceFlags, Caller, CommandFacts, Context, Declaration, HasAudience,
};
use fs_kernel_interfaces::module::{ModuleSeat, ProviderName};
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

fn seat(name: &str) -> ModuleSeat {
    ModuleSeat::verified_by_door(ProviderName::parse(name).expect("a provider name"))
        .expect("a name that maps to a profile")
}

/// Name, sender, and whether a module's seat is proven there (a bot, no run, a seat).
fn seat_senders() -> Vec<(&'static str, Context, bool)> {
    let run = || ProfileRef::named("sealed").expect("a name");
    vec![
        ("no seat at all", context(Actor::Bot), false),
        ("person", context(Actor::Person), false),
        ("person's run", context(Actor::Person).in_run(run()), false),
        ("bot's run", context(Actor::Bot).in_run(run()), false),
        (
            "module seat",
            context(Actor::Bot).as_module_seat(seat("groups")),
            true,
        ),
        // R-run: a run that carries a module seat is refused.
        (
            "run on a module seat",
            context(Actor::Bot)
                .as_module_seat(seat("groups"))
                .in_run(run()),
            false,
        ),
        // A person that carries a seat is no seat and no person.
        (
            "person actor with a seat",
            context(Actor::Person).as_module_seat(seat("groups")),
            false,
        ),
    ]
}

#[test]
fn only_a_module_seat_that_is_no_run_passes_module_seats() {
    let declared = Declaration::of(vec![
        facts("a.open"),
        facts("a.seat").for_module_seats_only(),
    ])
    .expect("a declaration");
    assert_eq!(
        facts("a.seat").for_module_seats_only().audience(),
        Audience::module_seats()
    );
    for (name, sender, is_seat) in seat_senders() {
        let ruled = Audience::module_seats().decide(&sender);
        assert_eq!(ruled.granted().is_some(), is_seat, "{name}");
        assert_eq!(declared.admit("a.seat", &sender).is_ok(), is_seat, "{name}");
        assert!(declared.admit("a.open", &sender).is_ok(), "{name}");
    }
}

#[test]
fn a_seat_only_no_is_forbidden_with_the_code_seat_only() {
    let (_, person, _) = seat_senders().remove(1);
    let Ruling::No(why) = Audience::module_seats().decide(&person) else {
        panic!("a person is no module seat");
    };
    assert_eq!(why.kind().status().code(), 403);
    assert_eq!(why.code().to_string(), "seat-only");
    let declared =
        Declaration::of(vec![facts("a.seat").for_module_seats_only()]).expect("a declaration");
    let refused = declared.admit("a.seat", &person).expect_err("seat only");
    assert_eq!(refused.detail(), "seat-only");
}

#[test]
fn a_module_seat_is_no_person_and_human_only_keeps_refusing_it() {
    for (name, sender, _) in seat_senders() {
        let carries = sender.module_seat().is_some();
        assert!(!(carries && sender.in_person()), "{name}");
    }
    let (_, seat_cx, _) = seat_senders().remove(4);
    assert!(
        Audience::people_in_person()
            .decide(&seat_cx)
            .granted()
            .is_none()
    );
}

#[test]
fn a_declaration_never_says_people_only_and_seat_only_or_reads_with_seat_only() {
    let both = facts("a.b").for_people_only().for_module_seats_only();
    assert!(Declaration::of(vec![both]).is_err());
    let read = facts("a.b").reading("list").for_module_seats_only();
    assert!(Declaration::of(vec![read]).is_err());
}

#[test]
fn a_seat_has_its_profile_and_a_name_that_does_not_map_makes_no_seat() {
    assert_eq!(seat("groups").profile().name(), "seat.groups");
    let upper = ProviderName::parse("Groups").expect("a provider name");
    assert!(ModuleSeat::verified_by_door(upper).is_none());
}

#[test]
fn the_flags_make_the_audience_and_seat_only_wins() {
    let said = |human_only, seat_only| {
        Audience::from_flags(AudienceFlags {
            human_only,
            seat_only,
        })
    };
    assert_eq!(said(false, false), Audience::anyone());
    assert_eq!(said(true, false), Audience::people_in_person());
    assert_eq!(said(false, true), Audience::module_seats());
    assert_eq!(said(true, true), Audience::module_seats());
}
