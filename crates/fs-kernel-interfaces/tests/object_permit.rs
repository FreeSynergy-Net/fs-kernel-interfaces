//! The object model base contract (`fs_kernel_interfaces::object`): permit, budget and the profile on the stamp. Needs feature `fake`.
#![cfg(feature = "fake")]
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use fs_kernel_interfaces::module::{Actor, Caller, Context, Refusal};
use fs_kernel_interfaces::object::CommandKey;
use fs_kernel_interfaces::object::{
    Answer, Asked, Budget, Command, ConditionSpec, DEPTH, Permit, ProfileRef, STEPS, Stamped, Used,
    refuse_profile_write,
};
use fs_kernel_interfaces::object::{CheckedName, KindName};
use fs_kernel_interfaces::owner::fake::person;
use fs_kernel_types::Utc;

fn ck(text: &str) -> CommandKey {
    CommandKey::parse(text).expect("a command key")
}

/// The kind `word`, checked.
fn kn(word: &str) -> KindName {
    KindName::parse(word).expect("a kind name")
}

fn seat(actor: Actor) -> Context {
    let caller = Caller::Connection(fs_kernel_os::link::Caller::made_up("1000", None));
    Context::from_connection(
        caller,
        actor,
        person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01"),
    )
}

fn sealed() -> ProfileRef {
    ProfileRef::named("sealed").expect("a name")
}

fn sent(key: &str) -> Stamped {
    Command::new(kn("Capture"), "Read", &ck(key)).stamped_by_run(
        seat(Actor::Bot),
        Utc::from_millis(0),
        sealed(),
    )
}

fn spec(kind: &str) -> ConditionSpec {
    let mut spec = ConditionSpec::default();
    spec.kind = kind.into();
    spec
}

fn permit(keys: &[&str], conditions: &[&str], steps: u64) -> Permit {
    Permit::of(
        keys.iter().map(|key| ck(key)),
        conditions.iter().map(|kind| spec(kind)).collect(),
        Budget::of([(STEPS, steps)]),
    )
    .expect("plain keys")
}

fn used(steps: u64) -> Used {
    let mut used = Used::default();
    used.count(STEPS, steps);
    used
}

fn detail<T: std::fmt::Debug>(result: Result<T, Refusal>) -> String {
    result.expect_err("refused").detail().to_owned()
}

fn ask<'a>(permit: &'a Permit, key: &str, steps: u64) -> Asked<'a> {
    permit
        .check(&sent(key), &used(steps))
        .expect("listed and inside the budget")
}

#[test]
fn the_empty_permit_allows_nothing() {
    let nothing = Permit::empty();
    let refused = nothing.check(&sent("capture.read"), &Used::default());
    assert_eq!(detail(refused), "outside profile `sealed`: command");
}

#[test]
fn a_listed_command_inside_the_budget_gives_the_conditions_to_ask() {
    let permit = permit(&["capture.read"], &["run.sealed"], 3);
    let asked = ask(&permit, "capture.read", 3);
    assert_eq!(asked.conditions(), [spec("run.sealed")]);
    let cleared = asked.answered(&[Answer::Yes]).expect("cleared");
    assert_eq!(cleared.profile(), &sealed());
    assert_eq!(cleared.command(), "capture.read");
    assert!(cleared.is_for(&sent("capture.read")));
    assert!(!cleared.is_for(&sent("capture.menu.open")));
    let other = ProfileRef::named("session").expect("a name");
    let elsewhere = Command::new(kn("Capture"), "Read", &ck("capture.read")).stamped_by_run(
        seat(Actor::Bot),
        Utc::from_millis(0),
        other,
    );
    assert!(!cleared.is_for(&elsewhere));
    let no_run = Command::new(kn("Capture"), "Read", &ck("capture.read"))
        .stamped_by_connection(seat(Actor::Bot), Utc::from_millis(0));
    assert!(!cleared.is_for(&no_run));
}

#[test]
fn a_condition_without_a_yes_is_refused() {
    let permit = permit(&["capture.read"], &["run.sealed", "power.on_mains"], 3);
    let answers: [&[Answer]; 5] = [
        &[],
        &[Answer::Yes],
        &[Answer::Yes, Answer::Open],
        &[Answer::No, Answer::Yes],
        &[Answer::Yes, Answer::Yes, Answer::Yes],
    ];
    for given in answers {
        let refused = ask(&permit, "capture.read", 1).answered(given);
        assert_eq!(detail(refused), "outside profile `sealed`: condition");
    }
}

#[test]
fn a_permit_without_conditions_is_cleared_through_the_same_call() {
    let permit = permit(&["capture.read"], &[], 3);
    assert!(ask(&permit, "capture.read", 1).answered(&[]).is_ok());
    assert!(
        ask(&permit, "capture.read", 1)
            .answered(&[Answer::Yes])
            .is_err()
    );
}

#[test]
fn a_stamp_without_a_profile_is_refused_by_every_permit() {
    let permit = permit(&["capture.read"], &[], 3);
    let plain = Command::new(kn("Capture"), "Read", &ck("capture.read"))
        .stamped_by_connection(seat(Actor::Bot), Utc::from_millis(0));
    assert_eq!(
        detail(permit.check(&plain, &used(1))),
        "outside profile: no profile"
    );
}

/// A fake store of the kind `Profile`: every write, by whatever command, passes the rule on the target first.
fn fake_profile_store_write(sent: &Stamped) -> Result<(), Refusal> {
    refuse_profile_write(sent.who())
}

#[test]
fn no_run_and_no_bot_writes_a_profile_by_whatever_command() {
    let at = Utc::from_millis(0);
    for key in [
        "profile.update",
        "value.set",
        "object.import",
        "object.restore",
        "history.revert",
    ] {
        let write = || Command::new(kn("Profile"), "Update", &ck(key)).on("urn:uuid:p1");
        let run_of_a_person = write().stamped_by_run(seat(Actor::Person), at, sealed());
        let run_of_a_bot = write().stamped_by_run(seat(Actor::Bot), at, sealed());
        let bot = write().stamped_by_connection(seat(Actor::Bot), at);
        let person = write().stamped_by_connection(seat(Actor::Person), at);
        assert!(fake_profile_store_write(&run_of_a_person).is_err(), "{key}");
        assert!(fake_profile_store_write(&run_of_a_bot).is_err(), "{key}");
        assert!(fake_profile_store_write(&bot).is_err(), "{key}");
        assert!(fake_profile_store_write(&person).is_ok(), "{key}");
    }
}

#[test]
fn a_command_that_is_not_listed_is_refused() {
    let permit = permit(&["capture.read"], &[], 3);
    let refused = permit.check(&sent("capture.menu.open"), &used(1));
    assert_eq!(detail(refused), "outside profile `sealed`: command");
}

#[test]
fn a_used_up_budget_is_refused() {
    let permit = permit(&["capture.read"], &[], 3);
    let refused = permit.check(&sent("capture.read"), &used(4));
    assert_eq!(detail(refused), "outside profile `sealed`: budget");
}

#[test]
fn a_counter_the_budget_does_not_list_has_the_limit_zero() {
    let permit = permit(&["capture.read"], &[], 3);
    let mut used = Used::default();
    used.count(DEPTH, 1);
    let refused = permit.check(&sent("capture.read"), &used);
    assert_eq!(detail(refused), "outside profile `sealed`: budget");
}

#[test]
fn a_permit_never_lists_wildcards_or_profile_commands() {
    for key in ["capture.*", "*", ""] {
        assert!(CommandKey::parse(key).is_err(), "{key}");
    }
    assert!(Permit::of([ck("profile.update")], Vec::new(), Budget::default()).is_err());
}

#[test]
fn meet_never_gives_more_than_either_side() {
    let own = permit(&["capture.read", "task.claim"], &["run.sealed"], 10);
    let asked = permit(
        &["capture.read", "capture.menu.open"],
        &["power.on_mains"],
        5,
    );
    let child = own.meet(&asked);
    assert!(child.lists("capture.read"));
    assert!(!child.lists("task.claim"));
    assert!(!child.lists("capture.menu.open"));
    assert_eq!(child.budget().limit(STEPS), 5);
    assert_eq!(
        ask(&child, "capture.read", 5).conditions(),
        [spec("run.sealed"), spec("power.on_mains")]
    );
    assert_eq!(asked.meet(&own).budget(), child.budget());
    assert_eq!(own.meet(&Permit::empty()), {
        let mut none = Permit::empty().meet(&own);
        none = none.meet(&Permit::empty());
        none
    });
}

#[test]
fn a_budget_meets_only_on_counters_both_list() {
    let both = Budget::of([(STEPS, 9), (DEPTH, 2)]).meet(&Budget::of([(STEPS, 4)]));
    assert_eq!(both.limit(STEPS), 4);
    assert_eq!(both.limit(DEPTH), 0);
}

#[test]
fn the_stamp_carries_the_profile_of_the_run_and_none_without_a_run() {
    assert_eq!(sent("capture.read").profile(), Some(&sealed()));
    let plain = Command::new(kn("Capture"), "Read", &ck("capture.read"))
        .stamped_by_connection(seat(Actor::Bot), Utc::from_millis(0));
    assert_eq!(plain.profile(), None);
    assert!(ProfileRef::named("").is_err());
    let seat_of_a_run = seat(Actor::Bot).in_run(sealed());
    assert_eq!(seat_of_a_run.run(), Some(&sealed()));
    let from_the_seat = Command::new(kn("Capture"), "Read", &ck("capture.read"))
        .stamped_by_connection(seat_of_a_run, Utc::from_millis(0));
    assert_eq!(from_the_seat.profile(), Some(&sealed()));
    assert!(refuse_profile_write(&seat(Actor::Person).in_run(sealed())).is_err());
    assert!(refuse_profile_write(&seat(Actor::Person)).is_ok());
    assert!(
        refuse_profile_write(&seat(Actor::Person).as_ai()).is_err(),
        "an AI seat on a person's connection is no person"
    );
    let other = ProfileRef::named("session").expect("a name");
    let twice = seat(Actor::Bot).in_run(sealed()).in_run(other);
    assert_eq!(twice.run(), Some(&sealed()));
}

/// CX-1: "a person themselves" and "the seat of a run" are asked from the context, in one place.
#[test]
fn in_person_is_a_person_without_a_run_and_nothing_else() {
    let rows = [
        (seat(Actor::Person), true, false),
        (seat(Actor::Bot), false, false),
        (seat(Actor::Person).in_run(sealed()), false, true),
        (seat(Actor::Bot).in_run(sealed()), false, true),
    ];
    for (n, (who, in_person, in_a_run)) in rows.iter().enumerate() {
        assert_eq!(who.in_person(), *in_person, "row {n}");
        assert_eq!(who.in_a_run(), *in_a_run, "row {n}");
        assert_eq!(
            refuse_profile_write(who).is_ok(),
            *in_person,
            "row {n}: a profile is written in person only"
        );
    }
}
