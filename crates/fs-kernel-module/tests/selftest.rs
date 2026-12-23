//! The suite against the fake in this process, and the counter-proof (rule 13): a fake that breaks a rule must turn the suite red.

mod common;

use common::{run, run_level, run_with};
use fs_kernel_interfaces::forms::{FORM_SOURCE_LEVEL, FORM_SOURCE_MIN_LEVEL};
use fs_kernel_module::Mode;
use tokio::task::LocalSet;

#[tokio::test(flavor = "current_thread")]
async fn the_strict_fake_passes_every_rule() {
    let r = LocalSet::new().run_until(run(Mode::Strict, true, 1)).await;
    assert!(r.failures().is_empty(), "{:#?}", r.failures());
    // Skipped by design: rule 9 on the locked set command, rule 12 (blob WITHOUT an image field; the next test runs it), L2-9 gone (no redaction), the filter rows, the tree cursor rows and the narrowToAi rows (not declared), the six rows HR1-HR6 (no people-only case; `tests/people_only.rs` runs them) and T3 (the fake does not read the type of the source).
    assert_eq!(r.skipped().len(), 13, "{:#?}", r.skipped());
    assert!(r.checked() > 60, "{}", r.checked());
}

#[tokio::test(flavor = "current_thread")]
async fn the_fake_without_image_and_with_two_boards_passes_too() {
    let r = LocalSet::new().run_until(run(Mode::Strict, false, 2)).await;
    assert!(r.failures().is_empty(), "{:#?}", r.failures());
    assert_eq!(r.skipped().len(), 13, "{:#?}", r.skipped()); // HR1-HR6 (no people-only case), rule 9 (locked set command), rule 20 (no image field), L2-9 gone, filter rows, tree rows, narrowToAi rows NA1-NA5, T3
}

#[tokio::test(flavor = "current_thread")]
async fn lax_shape_must_turn_rule_14_red() {
    let r = LocalSet::new()
        .run_until(run(Mode::LaxShape, true, 1))
        .await;
    println!("RED: {:#?}", r.failures());
    assert!(
        r.failures().iter().any(|f| f.starts_with("14 ")),
        "{:#?}",
        r.failures()
    );
    // A due value with a zone suffix is more than RFC 3339: rule 3 must refuse it.
    assert!(
        r.failures()
            .iter()
            .any(|f| f.starts_with("3 ") && f.contains("time field due")),
        "{:#?}",
        r.failures()
    );
}

#[tokio::test(flavor = "current_thread")]
async fn lax_scope_must_turn_rule_6_red_for_watch_and_changes() {
    let r = LocalSet::new()
        .run_until(run(Mode::LaxScope, true, 1))
        .await;
    println!("RED: {:#?}", r.failures());
    let six: Vec<_> = r
        .failures()
        .iter()
        .filter(|f| f.starts_with("6 "))
        .collect();
    assert_eq!(six.len(), 2, "{:#?}", r.failures());
    assert!(six.iter().any(|f| f.contains("at watch")), "{six:#?}");
    assert!(six.iter().any(|f| f.contains("at changes")), "{six:#?}");
    // `page` still refuses the unknown scope in this mode: only the two new checks go red.
    assert!(
        !r.failures()
            .iter()
            .any(|f| f == "6 unknown scope is an exception form-source-unknown-scope")
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_level_1_service_skips_rule_6_at_watch_and_changes() {
    let r = LocalSet::new()
        .run_until(run_level(Mode::Strict, true, 1, 1))
        .await;
    assert!(r.failures().is_empty(), "{:#?}", r.failures());
    assert!(
        r.skipped()
            .iter()
            .any(|s| s.starts_with("6 unknown scope at watch")),
        "{:#?}",
        r.skipped()
    );
}

#[tokio::test(flavor = "current_thread")]
async fn lax_errors_must_turn_the_suite_red() {
    let r = LocalSet::new()
        .run_until(run(Mode::LaxErrors, true, 1))
        .await;
    println!("RED: {:#?}", r.failures());
    assert!(
        !r.failures().is_empty(),
        "the suite did not notice a broken error channel"
    );
    assert!(
        r.failures().iter().any(|f| f.starts_with("8 ")),
        "{:#?}",
        r.failures()
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_level_1_service_skips_the_level_2_rules_and_never_passes_them() {
    let r = LocalSet::new()
        .run_until(run_level(Mode::Strict, true, 1, 1))
        .await;
    assert!(r.failures().is_empty(), "{:#?}", r.failures());
    let l2 = r.skipped().iter().filter(|s| s.starts_with("L2-")).count();
    assert_eq!(l2, 10, "{:#?}", r.skipped());
}

/// L2-12: a fake that runs a repeated step twice must turn L2-3 red.
#[tokio::test(flavor = "current_thread")]
async fn ignore_step_must_turn_l2_3_red() {
    let r = LocalSet::new()
        .run_until(run(Mode::IgnoreStep, true, 1))
        .await;
    println!("RED: {:#?}", r.failures());
    assert!(
        r.failures().iter().any(|f| f.starts_with("L2-3 ")),
        "{:#?}",
        r.failures()
    );
}

/// Counter-proof of rule 1 (levels are cumulative): a service below `FORM_SOURCE_MIN_LEVEL` is refused with the reason; one above
/// `FORM_SOURCE_LEVEL` runs and is checked only as far as the suite knows (`min(level, LEVEL)`).
#[tokio::test(flavor = "current_thread")]
async fn rule_1_refuses_below_min_and_takes_a_newer_level_using_only_what_it_knows() {
    let low = LocalSet::new()
        .run_until(run_with(
            Mode::Strict,
            FORM_SOURCE_MIN_LEVEL - 1,
            FORM_SOURCE_MIN_LEVEL - 1,
        ))
        .await;
    assert!(
        low.failures()
            .iter()
            .any(|f| f.starts_with("1 hello: level is at least FORM_SOURCE_MIN_LEVEL")),
        "{:#?}",
        low.failures()
    );
    // Level N+1 against a suite of level N: green, and the level 2 rules ran (none skipped for level).
    let newer = LocalSet::new()
        .run_until(run_with(
            Mode::Strict,
            FORM_SOURCE_LEVEL + 1,
            FORM_SOURCE_LEVEL + 1,
        ))
        .await;
    assert!(newer.failures().is_empty(), "{:#?}", newer.failures());
    assert!(
        newer
            .skipped()
            .iter()
            .all(|s| !s.contains("the service is level 1")),
        "{:#?}",
        newer.skipped()
    );
    // The fixture and `hello` must agree: a fake that says 2 while the fixture declares 1 is red.
    let liar = LocalSet::new()
        .run_until(run_with(Mode::IgnoreStep, 2, 1))
        .await;
    assert!(
        liar.failures()
            .iter()
            .any(|f| f.starts_with("1 hello: level is the level the fixture")),
        "{:#?}",
        liar.failures()
    );
    let ok = LocalSet::new()
        .run_until(run_with(
            Mode::Strict,
            FORM_SOURCE_MIN_LEVEL,
            FORM_SOURCE_MIN_LEVEL,
        ))
        .await;
    assert!(ok.failures().is_empty(), "{:#?}", ok.failures());
}

#[tokio::test(flavor = "current_thread")]
async fn a_function_neither_offered_nor_declared_away_must_turn_rule_23_red() {
    use fs_kernel_interfaces::object::{CheckedName, KindKey};
    use fs_kernel_module::conformance::run_conformance;
    use fs_kernel_module::{DeclaredKind, FakeFixture, FakeSource};
    let r = LocalSet::new()
        .run_until(async {
            let fake = FakeSource::new(Mode::Strict);
            // `card` in `records` without a word about `update`, `get`, `list`, `search`: silent, so red.
            let silent =
                vec![DeclaredKind::new(KindKey::parse("card").unwrap()).with_set("records", 1)];
            let fx = FakeFixture::new(capnp_rpc::new_client(fake)).with_kinds(silent);
            run_conformance(&fx).await
        })
        .await;
    let red: Vec<_> = r
        .failures()
        .iter()
        .filter(|f| f.starts_with("23 "))
        .collect();
    assert_eq!(red.len(), 5, "{:#?}", r.failures());
    assert!(
        red.iter()
            .any(|f| f.contains("set-function-neither: card.search"))
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_fixture_without_kinds_is_skipped_at_rule_23_not_passed() {
    use fs_kernel_module::conformance::run_conformance;
    use fs_kernel_module::{FakeFixture, FakeSource};
    let r = LocalSet::new()
        .run_until(async {
            let fake = FakeSource::new(Mode::Strict);
            run_conformance(&FakeFixture::new(capnp_rpc::new_client(fake)).with_kinds(Vec::new()))
                .await
        })
        .await;
    assert!(
        r.skipped().iter().any(|s| s.starts_with("23 ")),
        "{:#?}",
        r.skipped()
    );
}
