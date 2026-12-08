//! Rows T0-T3 against a small source that serves one form for two types, and the counter-proofs.

use std::rc::Rc;

use fs_interfaces::formsource_capnp::form_source;
use fs_interfaces::module::{PageQuery, ServedKey, TargetType};
use fs_module::conformance::{Report, run_conformance};
use fs_module::{DeclaredCommand, DeclaredForm, FormSourceFixture, Sample};
use tokio::task::LocalSet;

const FORM: &str = "tiles@1.1.0";

#[derive(Clone, Copy, PartialEq)]
enum Source {
    /// Reads `type` and keys by type and form.
    Reads,
    /// A source of before: never looks at `type`.
    Ignores,
    /// Reads it, but answers a type it does not serve with the first entry.
    FallsBack,
    /// A caller that names no type gets the LAST declared entry.
    LastWins,
}

fn kind(word: &str) -> TargetType {
    TargetType::parse(word).unwrap()
}

#[allow(clippy::unused_async_trait_impl)] // the trait is async; this source answers at once
impl form_source::Server for Source {
    async fn page(
        self: Rc<Self>,
        p: form_source::PageParams,
        mut r: form_source::PageResults,
    ) -> Result<(), capnp::Error> {
        let p = p.get()?;
        let mut query = PageQuery::default();
        query.form = p.get_form()?.to_str()?.into();
        if *self != Source::Ignores {
            query.source_type = TargetType::parse(p.get_type()?.to_str()?);
        }
        let key = |word| ServedKey::new(kind(word), FORM).unwrap();
        let (profile, person) = (key("Profile"), key("Person"));
        let mut served = vec![(&profile, ("p1", "label")), (&person, ("a1", "name"))];
        if *self == Source::LastWins && query.source_type.is_none() {
            served.reverse();
        }
        let mut found = query.pick(served.clone());
        if *self == Source::FallsBack && found.is_none() {
            found = Some(served[0].1);
        }
        let Some((id, path)) = found else {
            return Err(capnp::Error::failed("form-source-unknown-form".into()));
        };
        let page = r.get().init_page();
        let mut record = page.init_records(1).get(0);
        record.set_id(id);
        let mut value = record.init_values(1).get(0);
        value.set_path(path);
        value.set_text("x");
        Ok(())
    }
}

struct Fixture {
    source: Source,
    reads: bool,
}

impl FormSourceFixture for Fixture {
    fn client(&self) -> form_source::Client {
        capnp_rpc::new_client(self.source)
    }
    fn forms(&self) -> Vec<DeclaredForm> {
        [("Profile", "label"), ("Person", "name")]
            .map(|(word, field)| {
                let mut f = DeclaredForm::new(FORM, [field]);
                f.source_type = Some(kind(word));
                f
            })
            .into()
    }
    fn reads_source_type(&self) -> bool {
        self.reads
    }
    fn commands(&self) -> Vec<DeclaredCommand> {
        Vec::new()
    }
    fn samples(&self) -> Vec<Sample> {
        Vec::new()
    }
}

/// The report; only the rows T are the subject (this source serves `page` only).
async fn run(source: Source, reads: bool) -> Report {
    LocalSet::new()
        .run_until(async { run_conformance(&Fixture { source, reads }).await })
        .await
}

fn rows(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .filter(|l| {
            l.get(2..)
                .is_some_and(|rest| rest.starts_with(" source type"))
        })
        .map(|l| &l[..2])
        .collect()
}

#[tokio::test(flavor = "current_thread")]
async fn a_source_keyed_by_type_and_form_passes() {
    let r = run(Source::Reads, true).await;
    assert!(rows(&r.failures).is_empty(), "{:#?}", r.failures);
    assert!(rows(&r.skipped).is_empty(), "{:#?}", r.skipped);
    // The rules of before read only what a caller without a type reaches: the first declared.
    assert!(
        !r.failures.iter().any(|f| f.starts_with("3 ")),
        "{:#?}",
        r.failures
    );
}

#[tokio::test(flavor = "current_thread")]
async fn two_types_under_one_form_need_a_source_that_reads_the_type() {
    let r = run(Source::Ignores, false).await;
    assert_eq!(rows(&r.failures), ["T0"], "{:#?}", r.failures);
    assert_eq!(rows(&r.skipped), ["T3"], "{:#?}", r.skipped);
    // Claiming to read it while ignoring it is red too.
    let r = run(Source::Ignores, true).await;
    assert!(rows(&r.failures).contains(&"T1"), "{:#?}", r.failures);
    assert!(rows(&r.failures).contains(&"T3"), "{:#?}", r.failures);
}

#[tokio::test(flavor = "current_thread")]
async fn another_types_records_and_a_moved_default_turn_red() {
    let r = run(Source::FallsBack, true).await;
    assert!(
        rows(&r.failures).iter().all(|row| *row == "T3"),
        "{:#?}",
        r.failures
    );
    assert_ne!(rows(&r.failures), [] as [&str; 0]);
    let r = run(Source::LastWins, true).await;
    assert!(rows(&r.failures).contains(&"T2"), "{:#?}", r.failures);
}
