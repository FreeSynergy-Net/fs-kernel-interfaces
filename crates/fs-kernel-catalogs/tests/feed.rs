//! The source contract: a fake directory feed passes the kit, and each mutant is named by its row.

#![allow(clippy::items_after_statements, clippy::unnecessary_literal_bound)]

mod feed_fake;

use feed_fake::{Flaw, bench};
use fs_kernel_catalogs::conformance::run_feed;
use fs_kernel_catalogs::registry::Keyed;
use fs_kernel_catalogs::{
    Catalog, CatalogError, CatalogKind, Exchange, FeedRound, FeedSink, Grants, ImportNotice,
    Source, SourceFeed, SourceId,
};

fn source() -> Source {
    Source {
        id: SourceId("dir".into()),
        url: "/home/person/themes".into(),
        enabled: true,
        reference: false,
    }
}

fn failed(flaw: Flaw, grants: Grants) -> Vec<String> {
    let report = run_feed(&mut bench(flaw, grants));
    report
        .failures()
        .iter()
        .map(|f| f.rule().to_string())
        .collect()
}

#[test]
fn a_careful_feed_passes_for_a_kind_that_grants_something_and_for_one_that_grants_nothing() {
    assert_eq!(failed(Flaw::None, Grants::Something), Vec::<String>::new());
    assert_eq!(failed(Flaw::None, Grants::Nothing), Vec::<String>::new());
}

#[test]
fn each_mutant_is_named_by_its_row() {
    let cases = [
        (Flaw::DropsOnBad, "feed.bad-file-keeps-last-good"),
        (Flaw::SilentRemoval, "feed.removed-file-is-an-event"),
        (Flaw::HalfLoads, "feed.no-half-load"),
        (Flaw::Widens, "feed.no-widening"),
        (Flaw::ImportsPermit, "feed.no-permit-import"),
        (Flaw::AcceptsOutside, "feed.place-outside-refused"),
        (Flaw::NotIdempotent, "feed.scan-is-idempotent"),
    ];
    for (flaw, row) in cases {
        assert!(
            failed(flaw, Grants::Something).contains(&row.to_owned()),
            "{flaw:?}"
        );
    }
}

#[test]
fn a_kind_grants_something_unless_it_says_otherwise() {
    struct Plain;
    impl Keyed for Plain {
        fn key(&self) -> &'static str {
            "plain"
        }
    }
    impl CatalogKind for Plain {
        fn standard(&self) -> &str {
            "test"
        }
        fn open(&self, _: Vec<Source>) -> Result<Box<dyn Catalog>, CatalogError> {
            Err(CatalogError::Failed(String::new()))
        }
        fn exchanges(&self) -> Vec<Box<dyn Exchange>> {
            Vec::new()
        }
    }
    assert_eq!(Plain.grants(), Grants::Something);
    // The default `watch` says "not served".
    struct Quiet(Source);
    impl Keyed for Quiet {
        fn key(&self) -> &'static str {
            "quiet"
        }
    }
    impl SourceFeed for Quiet {
        fn source(&self) -> &Source {
            &self.0
        }
        fn scan(&self) -> FeedRound {
            FeedRound::default()
        }
    }
    struct Nobody;
    impl FeedSink for Nobody {
        fn round(&self, _: FeedRound) {}
    }
    assert!(matches!(
        Quiet(source()).watch(&Nobody),
        Err(CatalogError::Failed(_))
    ));
    assert!(matches!(
        Quiet(source()).attach_to(&Plain),
        Err(ImportNotice::Widening { .. })
    ));
    // The door refuses it whatever the feed says.
    assert!(matches!(
        fs_kernel_catalogs::attach(&Quiet(source()), &Plain),
        Err(ImportNotice::Widening { .. })
    ));
}
