//! Rows T0-T4 against a small source that serves one form for two types, and the counter-proofs.

use std::rc::Rc;

use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_interfaces::module::{AnsweredType, PageQuery, ServedKey, TargetType};
use fs_kernel_module::conformance::{Report, run_conformance};
use fs_kernel_module::{DeclaredCommand, DeclaredForm, FormSourceFixture, Sample};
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
    /// Reads the type but never echoes it.
    NoEcho,
    /// Reads the type and echoes it only on the first page of a walk.
    EchoesOnce,
    /// Its second type offers an unknown command and gives a value for a hidden field.
    LeaksPerson,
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
        let mut served = vec![
            (&profile, (&profile, ["p1", "p2"], "label")),
            (&person, (&person, ["a1", "a2"], "name")),
        ];
        if *self == Source::LastWins && query.source_type.is_none() {
            served.reverse();
        }
        let mut found = query.pick(served.clone());
        if *self == Source::FallsBack && found.is_none() {
            found = Some(served[0].1);
        }
        let Some((entry, ids, path)) = found else {
            return Err(capnp::Error::failed("form-source-unknown-form".into()));
        };
        let later = !p.get_cursor()?.get_opaque()?.is_empty();
        // Two records, `limit = 1` walks them one by one.
        let shown: &[&str] = match (p.get_limit(), later) {
            (1, false) => &ids[..1],
            (_, true) => &ids[1..],
            _ => &ids,
        };
        let more = p.get_limit() == 1 && !later;
        let mut out = r.get();
        let silent = matches!(self.as_ref(), Source::Ignores | Source::NoEcho)
            || (*self == Source::EchoesOnce && later);
        if !silent {
            out.set_type(AnsweredType::of(entry).as_str());
        }
        let mut records = out
            .reborrow()
            .init_page()
            .init_records(u32::try_from(shown.len()).unwrap_or(0));
        for (at, id) in (0u32..).zip(shown) {
            let mut record = records.reborrow().get(at);
            record.set_id(*id);
            if *self == Source::LeaksPerson && *entry == person {
                record.reborrow().init_may(1).set(0, "card.zap");
                record.reborrow().init_hidden(1).get(0).set_path(path);
            }
            let mut value = record.init_values(1).get(0);
            value.set_path(path);
            value.set_text("x");
        }
        if more {
            out.init_next().set_opaque(b"1");
        }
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

fn rows<T: AsRef<str>>(lines: &[T]) -> Vec<&str> {
    lines
        .iter()
        .map(AsRef::as_ref)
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
    assert!(rows(r.failures()).is_empty(), "{:#?}", r.failures());
    assert!(rows(r.skipped()).is_empty(), "{:#?}", r.skipped());
    // The rules of before read only what a caller without a type reaches: the first declared.
    assert!(
        !r.failures().iter().any(|f| f.starts_with("3 ")),
        "{:#?}",
        r.failures()
    );
}

#[tokio::test(flavor = "current_thread")]
async fn two_types_under_one_form_need_a_source_that_reads_the_type() {
    let r = run(Source::Ignores, false).await;
    assert_eq!(rows(r.failures()), ["T0"], "{:#?}", r.failures());
    assert_eq!(rows(r.skipped()), ["T3"], "{:#?}", r.skipped());
    // Claiming to read it while ignoring it is red too.
    let r = run(Source::Ignores, true).await;
    assert!(rows(r.failures()).contains(&"T1"), "{:#?}", r.failures());
    assert!(rows(r.failures()).contains(&"T3"), "{:#?}", r.failures());
}

#[tokio::test(flavor = "current_thread")]
async fn another_types_records_and_a_moved_default_turn_red() {
    let r = run(Source::FallsBack, true).await;
    assert!(
        rows(r.failures()).iter().all(|row| *row == "T3"),
        "{:#?}",
        r.failures()
    );
    assert_ne!(rows(r.failures()), [] as [&str; 0]);
    let r = run(Source::LastWins, true).await;
    assert!(rows(r.failures()).contains(&"T2"), "{:#?}", r.failures());
}

#[tokio::test(flavor = "current_thread")]
async fn a_missing_echo_on_any_page_turns_red() {
    for source in [Source::NoEcho, Source::EchoesOnce] {
        let r = run(source, true).await;
        assert!(!rows(r.failures()).is_empty(), "{:#?}", r.failures());
        assert!(
            rows(r.failures()).iter().all(|row| *row == "T4"),
            "{:#?}",
            r.failures()
        );
    }
}

#[tokio::test(flavor = "current_thread")]
async fn rights_and_hidden_rows_reach_the_second_type() {
    let r = run(Source::LeaksPerson, true).await;
    for row in ["11 RecordView.may", "19 a1:"] {
        assert!(
            r.failures()
                .iter()
                .any(|f| f.starts_with(row) && f.ends_with("(tiles@1.1.0 of Person)")),
            "{row}: {:#?}",
            r.failures()
        );
    }
    let clean = run(Source::Reads, true).await;
    assert!(
        !clean
            .failures()
            .iter()
            .any(|f| f.starts_with("11 RecordView") || f.starts_with("19 ")),
        "{:#?}",
        clean.failures()
    );
}

#[tokio::test(flavor = "current_thread")]
async fn reading_the_type_without_a_typed_form_fails() {
    struct Untyped;
    impl FormSourceFixture for Untyped {
        fn client(&self) -> form_source::Client {
            capnp_rpc::new_client(Source::Reads)
        }
        fn forms(&self) -> Vec<DeclaredForm> {
            vec![DeclaredForm::new(FORM, ["label"])]
        }
        fn reads_source_type(&self) -> bool {
            true
        }
        fn commands(&self) -> Vec<DeclaredCommand> {
            Vec::new()
        }
        fn samples(&self) -> Vec<Sample> {
            Vec::new()
        }
    }
    let r = LocalSet::new()
        .run_until(async { run_conformance(&Untyped).await })
        .await;
    assert_eq!(rows(r.failures()), ["T0"], "{:#?}", r.failures());
}
