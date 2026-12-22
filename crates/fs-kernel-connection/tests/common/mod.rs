//! Shared test objects: the fake, its entries, and a driver for the kit.
#![allow(dead_code, clippy::missing_panics_doc, clippy::must_use_candidate)]

use std::future::Future;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use async_trait::async_trait;
use fs_kernel_connection::fake::FakeFetch;
use fs_kernel_connection::kit::{Fixture, Scenarios};
use fs_kernel_connection::{
    ByteCap, Ctl, Fetch, FetchRefusal, Fetched, HeaderName, SourceParams, SourceRef, TimeCap,
};
use fs_kernel_types::Utc;

pub fn entry(name: &str) -> SourceRef {
    SourceRef::parse(name).expect("a name")
}

pub fn scenarios() -> Scenarios {
    Scenarios {
        ok: entry("sample.ok"),
        redirect_off_list: entry("sample.redirect-off-list"),
        redirect_http: entry("sample.redirect-http"),
        private: entry("sample.private"),
        mixed: entry("sample.mixed"),
        link_local: entry("sample.link-local"),
        http_endpoint: entry("sample.http-endpoint"),
        oversize: entry("sample.oversize"),
        slow: entry("sample.slow"),
        expiring: entry("sample.expiring"),
        credentialed: entry("sample.credentialed"),
        backslash: entry("sample.backslash"),
        percent_host: entry("sample.percent-host"),
        idna_host: entry("sample.idna-host"),
        trailing_dot: entry("sample.trailing-dot"),
        local_nat64: entry("sample.local-nat64"),
        relay_anycast: entry("sample.relay-anycast"),
        unresolved: entry("sample.unresolved"),
        ranged: entry("sample.ranged"),
        ranged_content: "0123456789".repeat(10).into_bytes(),
        range_ignored: entry("sample.range-ignored"),
        range_short: entry("sample.range-short"),
        range_mismatch: entry("sample.range-mismatch"),
    }
}

pub fn ctl(now: Utc) -> Ctl {
    Ctl::new(
        now,
        ByteCap::new(1024).expect("a cap"),
        TimeCap::new(Duration::from_secs(10)).expect("a cap"),
    )
}

/// One fake shared by the fetcher under test and the doors of the bench.
#[derive(Clone)]
pub struct Shared(pub Rc<FakeFetch>);

#[async_trait(?Send)]
impl Fetch for Shared {
    async fn fetch(
        &self,
        entry: &SourceRef,
        params: &SourceParams,
        ctl: &Ctl,
    ) -> Result<Fetched, FetchRefusal> {
        self.0.fetch(entry, params, ctl).await
    }
}

/// The fixture over any fetcher; the shared fake's doors are used for calls, headers and the network.
pub struct Bench<T: Fetch> {
    pub fetcher: T,
    pub fake: Rc<FakeFetch>,
    pub scenarios: Scenarios,
    pub extra_header: Option<HeaderName>,
}

/// The bench over the fake itself.
pub fn fake_bench() -> Bench<Shared> {
    let fake = Rc::new(FakeFetch::sample());
    Bench {
        fetcher: Shared(fake.clone()),
        fake,
        scenarios: scenarios(),
        extra_header: None,
    }
}

impl<T: Fetch> Fixture for Bench<T> {
    fn fetcher(&self) -> &dyn Fetch {
        &self.fetcher
    }

    fn scenarios(&self) -> &Scenarios {
        &self.scenarios
    }

    fn ctl(&self, now: Utc) -> Ctl {
        ctl(now)
    }

    fn network_calls(&self) -> usize {
        self.fake.network_calls()
    }

    fn sent_headers(&self) -> Vec<HeaderName> {
        let mut sent = self.fake.sent_headers();
        sent.extend(self.extra_header.clone());
        sent
    }

    fn set_offline(&mut self, offline: bool) {
        self.fake.set_offline(offline);
    }
}

pub fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("the fake is ready at once"),
    }
}
