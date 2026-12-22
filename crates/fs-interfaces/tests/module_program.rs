//! The calling program in the stamp: absent until the door writes it, never replaced, never taken from the claim.
//! Needs feature `fake`.
#![cfg(feature = "fake")]

use fs_kernel_interfaces::module::{
    Actor, Caller, Claimed, Context, PROGRAM_NAME_MAX, ProgramName,
};
use fs_kernel_interfaces::object::{Command, CommandKey, KindName};
use fs_kernel_interfaces::owner::fake::person;
use fs_kernel_types::{CheckedName, TypeProblem, Utc};

fn seat() -> Context {
    Context::from_connection(
        Caller::Connection {
            system_id: "1000".into(),
            system_name: None,
        },
        Actor::Person,
        person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01"),
    )
}

fn program(name: &str) -> ProgramName {
    ProgramName::parse(name).expect("a program name")
}

#[test]
fn a_new_connection_names_no_program_whatever_the_sender_claims() {
    let cx = seat().with_claimed(Claimed::new("settings", "settings#1", ""));
    assert_eq!(cx.program(), None);
    let stamped = Command::new(
        KindName::parse("Person").expect("a kind name"),
        "Update",
        &CommandKey::parse("person.update").expect("a command key"),
    )
    .stamped_by_connection(cx, Utc::from_millis(0));
    assert_eq!(stamped.program(), None);
}

#[test]
fn the_first_program_stays_through_a_claim_and_a_second_call() {
    let cx = seat()
        .of_program(program("calendars"))
        .of_program(program("settings"))
        .with_claimed(Claimed::new("settings", "", ""));
    assert_eq!(cx.program(), Some(&program("calendars")));
    let stamped = Command::new(
        KindName::parse("Person").expect("a kind name"),
        "Update",
        &CommandKey::parse("person.update").expect("a command key"),
    )
    .stamped_by_connection(cx, Utc::from_millis(0));
    assert_eq!(stamped.program(), Some(&program("calendars")));
}

#[test]
fn a_name_is_the_short_form() {
    assert_eq!(
        ProgramName::of_installed("fs-calendars"),
        Ok(program("calendars"))
    );
    assert_eq!(
        ProgramName::of_installed("calendars"),
        Ok(program("calendars"))
    );
    assert_eq!(program("a-1").as_str(), "a-1");
    assert_eq!(
        ProgramName::parse("fs-calendars"),
        Err(TypeProblem::NotInList)
    );
    assert_eq!(
        ProgramName::of_installed("fs-fs-x"),
        Err(TypeProblem::NotInList)
    );
}

#[test]
fn what_is_no_name_is_refused() {
    assert_eq!(ProgramName::parse(""), Err(TypeProblem::Empty));
    assert_eq!(ProgramName::of_installed("fs-"), Err(TypeProblem::Empty));
    for bad in ["Calendars", "-a", "a-", "a--b", "a.b", "a/b", "..", "a b"] {
        assert_eq!(
            ProgramName::parse(bad),
            Err(TypeProblem::Character),
            "{bad}"
        );
    }
    for taken in ["language", "con", "prn", "aux", "nul", "com1", "lpt9"] {
        assert_eq!(
            ProgramName::parse(taken),
            Err(TypeProblem::NotInList),
            "{taken}"
        );
    }
    assert!(ProgramName::parse("com10").is_ok());
    assert!(ProgramName::parse(&"a".repeat(PROGRAM_NAME_MAX)).is_ok());
    assert_eq!(
        ProgramName::parse(&"a".repeat(PROGRAM_NAME_MAX + 1)),
        Err(TypeProblem::TooLong)
    );
}
