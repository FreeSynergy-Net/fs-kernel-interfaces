//! `FakeCore::revert` closes on what it does not know: a change whose command the record does not name, or names a
//! command that is not declared, is taken back by nobody (`not-revertible` 422).
//!
//! Pattern: Specification test of the rule at `ModuleCore::revert`, against the fake.

mod common;

use common::{at, call, cx, sent};
use fs_interfaces::module::{Actor, ModuleCore, StepRef};
use fs_module::{FakeCore, Mode};

async fn refused_to_everyone(made_by: Option<&str>) {
    let core = FakeCore::new(Mode::Strict).people_only("card.move");
    let person = cx("net.example.prog");
    let mut bot = person.clone();
    bot.actor = Actor::Bot;
    let moved = core
        .apply(&sent(
            &person,
            call("card.move", "c1", &[("column", "done")]),
        ))
        .await
        .unwrap()
        .change
        .unwrap();
    core.set_made_by(&moved.activity, made_by);
    for (who, name) in [(&bot, "bot"), (&person, "person")] {
        let no = core
            .revert(who, &moved.activity, StepRef::new("run-un", name), at())
            .await
            .unwrap_err();
        assert_eq!(
            (no.kind.as_str(), no.status),
            ("not-revertible", 422),
            "{name}"
        );
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_change_without_a_recorded_command_is_taken_back_by_nobody() {
    refused_to_everyone(None).await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_change_of_a_command_no_longer_declared_is_taken_back_by_nobody() {
    refused_to_everyone(Some("card.gone")).await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_change_nobody_made_stays_unknown() {
    let core = FakeCore::new(Mode::Strict);
    let no = core
        .revert(
            &cx("net.example.prog"),
            "00000000-0000-7000-8000-000000000000",
            StepRef::new("run-un", "s"),
            at(),
        )
        .await
        .unwrap_err();
    assert_eq!((no.kind.as_str(), no.status), ("unknown-change", 404));
}
