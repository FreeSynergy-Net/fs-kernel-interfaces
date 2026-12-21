//! Kit rows RC1-RC4: `Context::reconnected` copies a person's own context onto another connection and refuses everything else.
#![cfg(feature = "fake")]

use fs_kernel_interfaces::module::{
    Actor, Caller, Connection, Context, Initiator, ModuleSeat, ProviderName,
};
use fs_kernel_interfaces::object::{CheckedName, ProfileRef};
use fs_kernel_interfaces::owner::fake::person;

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

#[test]
fn rc1_a_person_gets_a_copy_equal_except_for_the_connection() {
    let (first, own) = (Connection::new(), Connection::new());
    let original = context(Actor::Person)
        .over(&first)
        .started_by(Initiator::Person);
    let copy = original.reconnected(&own).expect("a person's copy");
    assert!(copy.link().same(&own.link()));
    assert!(!copy.link().same(original.link()));
    assert_eq!(copy.person(), original.person());
    assert_eq!(copy.actor(), original.actor());
    assert_eq!(copy.caller(), original.caller());
    assert_eq!(copy.program(), original.program());
    assert_eq!(copy.initiator(), original.initiator());
    assert_eq!(copy.claimed().clone(), original.claimed().clone());
    assert!(copy.in_person());
}

#[test]
fn rc2_a_run_gets_none() {
    let own = Connection::new();
    let run = context(Actor::Person).in_run(ProfileRef::named("sealed").expect("a name"));
    assert!(run.reconnected(&own).is_none());
}

#[test]
fn rc3_a_module_seat_gets_none() {
    let own = Connection::new();
    let provider = ProviderName::parse("p").expect("a provider");
    let seat = ModuleSeat::verified_by_door(provider).expect("a seat");
    assert!(
        context(Actor::Person)
            .as_module_seat(seat)
            .reconnected(&own)
            .is_none()
    );
}

#[test]
fn rc4_an_ai_seat_and_a_bot_get_none() {
    let own = Connection::new();
    assert!(context(Actor::Person).as_ai().reconnected(&own).is_none());
    assert!(context(Actor::Bot).reconnected(&own).is_none());
}
