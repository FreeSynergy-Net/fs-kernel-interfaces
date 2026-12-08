//! Rows HR0-HR3 of the suite against the fake (a person and a bot on the same board), and the counter-proofs: a fake
//! that lets a bot take back a people-only change, one that refuses the bot every revert, and a fixture that declares
//! `human_only` but brings no case must all turn the suite red.
//!
//! Pattern: Specification test over the kit rows (in process, two connections to one fake).

use fs_module::conformance::{Report, run_conformance};
use fs_module::{FakeFixture, FakeSource, Mode, PeopleOnlyCase, Sample};
use tokio::task::LocalSet;

const COMMAND: &str = "card.move";
const OPEN: &str = "card.create";

fn sample(command: &str) -> Sample {
    FakeSource::samples()
        .into_iter()
        .find(|s| s.command == command)
        .unwrap()
}

async fn run_with(mode: Mode, declared: bool, open: &str) -> Report {
    let person = FakeSource::new(mode);
    let person = if declared {
        person.people_only(COMMAND)
    } else {
        person
    };
    let bot = capnp_rpc::new_client(person.bot_connection());
    let case = PeopleOnlyCase::new(sample(COMMAND), sample(open), bot);
    let fx = FakeFixture::new(capnp_rpc::new_client(person)).with_people_only(case);
    run_conformance(&fx).await
}

async fn run(mode: Mode, declared: bool) -> Report {
    run_with(mode, declared, OPEN).await
}

fn of_rows(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .filter(|l| l.starts_with("HR"))
        .map(|l| &l[..3])
        .collect()
}

#[tokio::test(flavor = "current_thread")]
async fn a_bot_cannot_take_back_what_only_a_person_may_do() {
    let r = LocalSet::new().run_until(run(Mode::Strict, true)).await;
    assert!(r.failures.is_empty(), "{:#?}", r.failures);
    assert!(of_rows(&r.skipped).is_empty(), "{:#?}", r.skipped);
}

#[tokio::test(flavor = "current_thread")]
async fn a_fake_that_lets_the_bot_revert_turns_the_rows_red() {
    let r = LocalSet::new().run_until(run(Mode::BotReverts, true)).await;
    // HR1 red: the bot took the change back. HR2 red by consequence: nothing is left for the person to take back.
    assert_eq!(of_rows(&r.failures), ["HR1", "HR2"], "{:#?}", r.failures);
    assert_eq!(of_rows(&r.skipped), ["HR3"], "{:#?}", r.skipped);
}

#[tokio::test(flavor = "current_thread")]
async fn a_module_that_keeps_no_people_only_command_fails_the_rows_it_claims() {
    // the fixture says "human_only", the service does not keep it: the bot's revert goes through
    let r = LocalSet::new().run_until(run(Mode::Strict, false)).await;
    assert_eq!(of_rows(&r.failures), ["HR1", "HR2"], "{:#?}", r.failures);
}

#[tokio::test(flavor = "current_thread")]
async fn a_seat_that_may_take_nothing_back_proves_nothing() {
    let r = LocalSet::new()
        .run_until(run(Mode::BotNeverReverts, true))
        .await;
    assert_eq!(of_rows(&r.failures), ["HR0"], "{:#?}", r.failures);
    assert_eq!(
        of_rows(&r.skipped),
        ["HR1", "HR2", "HR3"],
        "{:#?}",
        r.skipped
    );
}

#[tokio::test(flavor = "current_thread")]
async fn the_control_may_not_be_a_people_only_command() {
    let r = LocalSet::new()
        .run_until(run_with(Mode::Strict, true, COMMAND))
        .await;
    assert_eq!(of_rows(&r.failures), ["HR0"], "{:#?}", r.failures);
}

#[tokio::test(flavor = "current_thread")]
async fn a_declared_people_only_command_without_a_case_is_red() {
    let r = LocalSet::new()
        .run_until(async {
            let fx = FakeFixture::new(capnp_rpc::new_client(FakeSource::new(Mode::Strict)))
                .declaring_people_only(COMMAND);
            run_conformance(&fx).await
        })
        .await;
    assert_eq!(of_rows(&r.failures), ["HR1"], "{:#?}", r.failures);
    assert_eq!(of_rows(&r.skipped), ["HR2", "HR3"], "{:#?}", r.skipped);
}
