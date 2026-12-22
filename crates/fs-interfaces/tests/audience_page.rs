//! Kit rows PA1-PA9: a read form that declares the audience `not_ai` refuses what an AI is; a form with none stays open.
#![cfg(feature = "fake")]

use fs_kernel_interfaces::module::{
    Actor, Audience, Caller, Context, Declaration, Initiator, ModuleSeat, ProviderName,
};
use fs_kernel_interfaces::object::{CheckedName, ProfileRef};
use fs_kernel_interfaces::owner::fake::person;

const FORM: &str = "answers@1.0.0";
const OPEN: &str = "list@1.0.0";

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

fn declared() -> Declaration {
    Declaration::default().not_for_ai_on_page(FORM)
}

fn reads(sender: &Context) -> bool {
    declared().admit_page(FORM, sender).is_ok()
}

#[test]
fn pa1_a_person_in_person_reads() {
    assert!(reads(&context(Actor::Person)));
}

#[test]
fn pa2_a_run_a_person_started_reads() {
    let seat = context(Actor::Bot)
        .in_run(run())
        .started_by(Initiator::Person);
    assert!(reads(&seat));
}

#[test]
fn pa3_an_ai_seat_is_refused_with_the_audience_code() {
    let err = declared()
        .admit_page(FORM, &context(Actor::Bot).as_ai())
        .expect_err("an AI seat");
    assert_eq!(err.status().code(), 403);
    assert_eq!(err.detail(), "ai-not-allowed");
}

#[test]
fn pa4_a_run_an_ai_started_is_refused() {
    let seat = context(Actor::Person)
        .in_run(run())
        .started_by(Initiator::Ai);
    assert!(!reads(&seat));
}

#[test]
fn pa5_a_bot_is_refused() {
    assert!(!reads(&context(Actor::Bot)));
}

#[test]
fn pa6_a_module_seat_is_refused() {
    let provider = ProviderName::parse("groups").expect("a provider name");
    let module = ModuleSeat::verified_by_door(provider).expect("a seat");
    assert!(!reads(&context(Actor::Bot).as_module_seat(module)));
}

#[test]
fn pa7_an_unplaceable_initiator_is_refused() {
    let unknown = context(Actor::Person)
        .in_run(run())
        .started_by(Initiator::Unknown);
    assert!(!reads(&unknown));
    assert!(!reads(&context(Actor::Person).in_run(run())));
}

#[test]
fn pa8_a_form_with_no_audience_stays_open_to_everyone() {
    let ai = context(Actor::Bot).as_ai();
    assert!(declared().admit_page(OPEN, &ai).is_ok());
    assert!(Declaration::default().admit_page(FORM, &ai).is_ok());
}

#[test]
fn pa9_mutant_a_declaration_that_forgets_its_page_audience_lets_an_ai_in() {
    // The row's own mutant: the same declaration WITHOUT the audience must differ from the declared one for an AI seat.
    let ai = context(Actor::Bot).as_ai();
    assert!(Declaration::default().admit_page(FORM, &ai).is_ok());
    assert!(declared().admit_page(FORM, &ai).is_err());
    // Any audience can be declared, not only not_ai: people in person refuses a person's run.
    let strict = Declaration::default().with_page_audience(FORM, Audience::people_in_person());
    let seat = context(Actor::Person)
        .in_run(run())
        .started_by(Initiator::Person);
    assert!(strict.admit_page(FORM, &seat).is_err());
}
