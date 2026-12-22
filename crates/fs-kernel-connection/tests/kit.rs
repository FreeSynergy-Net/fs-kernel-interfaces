//! The kit over the fake and over fetchers that each break one row.

mod common;

use async_trait::async_trait;
use common::{Bench, Shared, fake_bench, now, scenarios};
use fs_kernel_connection::fake::FakeFetch;
use fs_kernel_connection::kit::{self, FetchSuite, Options, Report, RuleId, run};
use fs_kernel_connection::{
    Ctl, Fetch, FetchRefusal, Fetched, HeaderName, Served, SourceParams, SourceRef,
};
use std::cell::Cell;
use std::rc::Rc;

/// The fake, with one thing changed on the way out.
enum Fault {
    Honest,
    LetsRedirectThrough,
    WrongWordForPrivate,
    NeverCaches,
    OfflineAsFresh,
}

struct Broken {
    fake: Shared,
    fault: Fault,
    calls: Cell<i64>,
}

#[async_trait(?Send)]
impl Fetch for Broken {
    async fn fetch(
        &self,
        entry: &SourceRef,
        params: &SourceParams,
        ctl: &Ctl,
    ) -> Result<Fetched, FetchRefusal> {
        match self.fault {
            Fault::LetsRedirectThrough if entry == &scenarios().redirect_off_list => {
                self.fake.fetch(&scenarios().ok, params, ctl).await
            }
            Fault::WrongWordForPrivate => {
                let answer = self.fake.fetch(entry, params, ctl).await;
                answer.map_err(|r| {
                    if r == FetchRefusal::Private {
                        FetchRefusal::OffList
                    } else {
                        r
                    }
                })
            }
            Fault::NeverCaches => {
                // Every call looks a day later than the one before: the cache never holds.
                self.calls.set(self.calls.get() + 1);
                let skewed = ctl.at(fs_kernel_types::Utc::from_millis(
                    ctl.now().millis() + self.calls.get() * 86_400_000,
                ));
                self.fake.fetch(entry, params, &skewed).await
            }
            Fault::OfflineAsFresh => {
                let answer = self.fake.fetch(entry, params, ctl).await;
                answer.map(|f| f.served_as(Served::Network))
            }
            Fault::Honest | Fault::LetsRedirectThrough => self.fake.fetch(entry, params, ctl).await,
        }
    }
}

fn broken(fault: Fault, extra: Option<&str>) -> Bench<Broken> {
    // The fetcher and the doors of the bench are the same fake: the fault sits in front of it.
    let fake = Rc::new(FakeFetch::sample());
    Bench {
        fetcher: Broken {
            fake: Shared(fake.clone()),
            fault,
            calls: Cell::new(0),
        },
        fake,
        scenarios: scenarios(),
        extra_header: extra.map(|h| HeaderName::parse(h).unwrap()),
    }
}

fn report(mut fixture: impl kit::Fixture) -> Report {
    now(run(&FetchSuite, &mut fixture, &Options::default()))
}

fn failed(report: &Report) -> Vec<RuleId> {
    report.failures.iter().map(|f| f.rule).collect()
}

#[test]
fn the_fake_passes_every_row() {
    let report = report(fake_bench());
    assert_eq!(failed(&report), []);
    assert_eq!(report.checked, 14);
    assert_eq!(report.skipped.len(), 0);
}

#[test]
fn a_cookie_that_goes_out_is_caught() {
    assert_eq!(
        failed(&report(broken(Fault::Honest, Some("Cookie")))),
        [kit::NO_CREDENTIAL_SENT]
    );
}

#[test]
fn a_redirect_that_gets_through_is_caught() {
    let rows = failed(&report(broken(Fault::LetsRedirectThrough, None)));
    assert!(rows.contains(&kit::REDIRECT_OFF_LIST), "{rows:?}");
}

#[test]
fn a_private_address_refused_with_the_wrong_word_is_caught() {
    let rows = failed(&report(broken(Fault::WrongWordForPrivate, None)));
    assert!(
        rows.contains(&kit::PRIVATE_ADDRESS) && rows.contains(&kit::ANY_LOOPBACK),
        "{rows:?}"
    );
}

#[test]
fn a_fetcher_that_asks_the_source_before_expires_is_caught() {
    let rows = failed(&report(broken(Fault::NeverCaches, None)));
    assert!(rows.contains(&kit::EXPIRES), "{rows:?}");
}

#[test]
fn an_offline_answer_that_hides_its_age_is_caught() {
    let rows = failed(&report(broken(Fault::OfflineAsFresh, None)));
    assert!(rows.contains(&kit::OFFLINE_AGED), "{rows:?}");
}
