//! The rows W0-W10 (`where` on `page`) against a small filtering source, and the counter-proofs: a source that breaks a rule
//! turns exactly that row red.
//!
//! Pattern: Template Method (one fixture, the broken kind is the only difference).

mod filter_source;

use filter_source::{Broken, FORM, PLAIN, Source, is};
use fs_interfaces::formsource_capnp::form_source;
use fs_interfaces::object::ConditionSpec;
use fs_module::conformance::{Report, run_conformance};
use fs_module::{DeclaredCommand, DeclaredForm, FilterCase, FormSourceFixture, Sample};
use tokio::task::LocalSet;

fn client(owner: bool, broken: Broken) -> form_source::Client {
    capnp_rpc::new_client(Source { owner, broken })
}

struct Fixture(Broken);

impl FormSourceFixture for Fixture {
    fn client(&self) -> form_source::Client {
        client(true, self.0)
    }
    fn forms(&self) -> Vec<DeclaredForm> {
        [FORM, PLAIN]
            .map(|key| DeclaredForm {
                key: key.into(),
                scope: String::new(),
                fields: vec!["title".into(), "secret".into()],
            })
            .into()
    }
    fn commands(&self) -> Vec<DeclaredCommand> {
        Vec::new()
    }
    fn samples(&self) -> Vec<Sample> {
        Vec::new()
    }
    fn filter(&self) -> Option<FilterCase> {
        let mut c = FilterCase::new(FORM, client(false, self.0), "r1");
        c.secret_is = is("secret", "s");
        c.secret_not = is("secret", "x");
        c.visible_is = is("title", "t");
        c.always = is("title", "*");
        c.far = is("title", "z");
        c.far_records = vec!["r5".into()];
        let mut deep = is("title", "t");
        for _ in 0..6 {
            let mut outer = ConditionSpec::default();
            outer.kind = "not".into();
            outer.parts = vec![deep];
            deep = outer;
        }
        c.beyond = vec![deep];
        c.borrowed.kind = "member".into();
        c.unfilterable = Some((PLAIN.into(), String::new()));
        Some(c)
    }
}

/// The failed filter rows. The other rules are not the subject here (this source serves `page` only).
async fn red(broken: Broken) -> Vec<String> {
    let r: Report = LocalSet::new()
        .run_until(async { run_conformance(&Fixture(broken)).await })
        .await;
    assert!(
        !r.skipped.iter().any(|s| s.starts_with('W')),
        "{:#?}",
        r.skipped
    );
    r.failures
        .into_iter()
        .filter(|f| f.starts_with('W'))
        .collect()
}

#[tokio::test(flavor = "current_thread")]
async fn a_strict_source_passes_the_filter_rows() {
    let failed = red(Broken::Nothing).await;
    assert!(failed.is_empty(), "{failed:#?}");
}

#[tokio::test(flavor = "current_thread")]
async fn each_broken_source_turns_its_row_red() {
    for (broken, rows) in [
        (Broken::ReadsTheStore, &["W1 ", "W2 "][..]),
        (Broken::CountsTheStore, &["W1 ", "W4 "][..]),
        (Broken::IgnoresUnknown, &["W0 ", "W5 "][..]),
        (Broken::Unfiltered, &["W0 ", "W6 "][..]),
        (Broken::BorrowsRights, &["W10 "][..]),
        (
            Broken::IgnoresWhere,
            &["W0 single-record", "W0 cards-in-columns"][..],
        ),
        (Broken::OpenIsYesInAll, &["W3 all"][..]),
        (
            Broken::OtherOrder,
            &["W7 an always-Yes filter gives the owner"][..],
        ),
        (
            Broken::CountsInvisible,
            &["W7 an always-Yes filter gives the second asker"][..],
        ),
        (Broken::CutsDeep, &["W8 beyond"][..]),
        (Broken::StopsAtBound, &["W9 a short page"][..]),
    ] {
        let failed = red(broken).await;
        for row in rows {
            assert!(
                failed.iter().any(|f| f.starts_with(row)),
                "{row}: {failed:#?}"
            );
        }
    }
}
