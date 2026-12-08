//! `command_of` of `FakeCore`, and `admit_revert` over it: the way a wrapper takes a change back.
//!
//! Pattern: Specification test of the contract (`ModuleCore::command_of`, `admit_revert`), against the fake.

// These tests read the 0.6 fields of `Refusal`, deprecated since 0.6.4: they hold that the fields answer as before.
#![allow(deprecated)]
#![allow(clippy::result_large_err)] // `Refusal` is the error type of the contract

mod common;

use common::{bot_cx, call, cx, sent, take_back};
use fs_interfaces::module::{
    Applied, ChangeKind, Context, ModuleCore, Refusal, StepRef, admit_revert,
};
use fs_interfaces::object::ProfileRef;
use fs_module::{FakeCore, Mode};

const NEVER: &str = "00000000-0000-7000-8000-000000000000";

/// `take_back` with a step of this run.
async fn through_the_door(
    core: &FakeCore,
    who: &Context,
    change: &str,
    step: &str,
) -> Result<Applied, Refusal> {
    take_back(core, who, change, StepRef::new("run-po", step)).await
}

async fn moved(core: &FakeCore, who: &Context) -> String {
    core.apply(&sent(who, call("card.move", "c1", &[("column", "done")])))
        .await
        .unwrap()
        .change
        .unwrap()
        .activity
}

#[tokio::test(flavor = "current_thread")]
async fn a_change_its_undo_and_the_undo_of_that_name_the_same_command() {
    let (core, c) = (FakeCore::new(Mode::Strict), cx("p"));
    let mut change = moved(&core, &c).await;
    for step in ["undo", "redo"] {
        assert_eq!(
            core.command_of(&c, &change).await,
            Ok(Some("card.move".into()))
        );
        change = through_the_door(&core, &c, &change, step)
            .await
            .unwrap()
            .change
            .unwrap()
            .activity;
    }
    assert_eq!(
        core.command_of(&c, &change).await,
        Ok(Some("card.move".into()))
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_foreign_change_answers_like_one_that_never_was() {
    let core = FakeCore::new(Mode::Strict).closed_to("stranger");
    let change = moved(&core, &cx("p")).await;
    let stranger = cx("stranger");
    let mut refusals = Vec::new();
    for id in [change.as_str(), NEVER, "no change id"] {
        assert_eq!(core.command_of(&stranger, id).await, Ok(None), "{id}");
        refusals.push(admit_revert(&core, &stranger, id).await.unwrap_err());
    }
    assert_eq!(
        (refusals[0].kind.as_str(), refusals[0].status),
        ("unknown-change", 404)
    );
    assert!(refusals.iter().all(|r| *r == refusals[0]), "{refusals:?}");
}

#[tokio::test(flavor = "current_thread")]
async fn the_undo_of_a_people_only_command_is_for_the_person_only() {
    let core = FakeCore::new(Mode::Strict).people_only("card.move");
    let person = cx("net.example.prog");
    let bot = bot_cx("net.example.prog");
    let in_a_run = person.clone().in_run(ProfileRef::named("sealed").unwrap());
    let change = moved(&core, &person).await;
    for (who, name) in [(&bot, "bot"), (&in_a_run, "run")] {
        let no = through_the_door(&core, who, &change, name)
            .await
            .unwrap_err();
        assert_eq!((no.kind.as_str(), no.status), ("forbidden", 403), "{name}");
    }
    let undo = through_the_door(&core, &person, &change, "person")
        .await
        .unwrap()
        .change
        .unwrap();
    assert_eq!(undo.kind, ChangeKind::Undo);
    // the undo belongs to the same command: the bot cannot redo it either
    let no = through_the_door(&core, &bot, &undo.activity, "redo")
        .await
        .unwrap_err();
    assert_eq!(no.status, 403);
}

#[tokio::test(flavor = "current_thread")]
async fn a_bot_takes_back_what_a_bot_may_send() {
    let core = FakeCore::new(Mode::Strict).people_only("card.delete");
    let bot = bot_cx("net.example.prog");
    let change = moved(&core, &bot).await;
    let undo = through_the_door(&core, &bot, &change, "s").await.unwrap();
    assert_eq!(undo.change.unwrap().kind, ChangeKind::Undo);
}
