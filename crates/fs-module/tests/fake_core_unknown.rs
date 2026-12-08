//! What is unknown closes: a change whose command the record does not name (`unknown-change` 404), or names a command
//! that is not declared (`not-revertible` 422), is taken back by nobody.
//!
//! Pattern: Specification test of `admit_revert`, against the fake.

// These tests read the 0.6 fields of `Refusal`, deprecated since 0.6.4: they hold that the fields answer as before.
#![allow(deprecated)]

mod common;

use common::{bot_cx, call, cx, sent};
use fs_interfaces::module::{ModuleCore, admit_revert};
use fs_module::{FakeCore, Mode};

async fn refused_to_everyone(made_by: Option<&str>, refusal: (&str, u16)) {
    let core = FakeCore::new(Mode::Strict).people_only("card.move");
    let person = cx("net.example.prog");
    let bot = bot_cx("net.example.prog");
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
        let no = admit_revert(&core, who, &moved.activity).await.unwrap_err();
        assert_eq!((no.kind.as_str(), no.status), refusal, "{name}");
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_change_without_a_recorded_command_is_taken_back_by_nobody() {
    refused_to_everyone(None, ("unknown-change", 404)).await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_change_of_a_command_no_longer_declared_is_taken_back_by_nobody() {
    refused_to_everyone(Some("card.gone"), ("not-revertible", 422)).await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_change_nobody_made_stays_unknown() {
    let core = FakeCore::new(Mode::Strict);
    let who = cx("net.example.prog");
    let no = admit_revert(&core, &who, "00000000-0000-7000-8000-000000000000")
        .await
        .unwrap_err();
    assert_eq!((no.kind.as_str(), no.status), ("unknown-change", 404));
}
