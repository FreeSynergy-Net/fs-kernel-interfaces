//! The recorded fake fetch.
//!
//! Pattern: Strategy - answers from recorded entries, follows recorded redirects, checks every hop with the address rule, keeps
//! a cache and records the headers it "sent". No network.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::net::IpAddr;

use async_trait::async_trait;
use fs_kernel_types::Utc;

use super::DataProblem;
use super::cache::Remembered;
use super::load::{Loaded, load};
use super::range::answer_range;
use super::recorded::{Answer, RecordedEntry, Reply};
use crate::{
    AttributionRef, ByteCap, CacheFacts, Ctl, Fetch, FetchRefusal, Fetched, HeaderName,
    LimiterHint, Served, SourceParams, SourceRef,
};

const SAMPLE: &str = include_str!("../../data/sample.toml");
/// The most redirects the fake follows.
const MAX_REDIRECTS: usize = 5;
/// The one header the fake sends: the project identity.
const USER_AGENT: &str = "user-agent";

/// A fetch over recorded data: no network, every refusal and every answer is what the recording says.
#[derive(Debug)]
pub struct FakeFetch {
    attribution: AttributionRef,
    dns: HashMap<String, Vec<IpAddr>>,
    entries: HashMap<SourceRef, RecordedEntry>,
    pages: HashMap<String, Reply>,
    cache: RefCell<HashMap<(SourceRef, String), Remembered>>,
    sent: RefCell<Vec<HeaderName>>,
    calls: Cell<usize>,
    offline: Cell<bool>,
}

impl FakeFetch {
    /// The fake over the shipped sample data (`data/sample.toml`).
    ///
    /// # Panics
    /// Never: the shipped file is checked by a test.
    #[must_use]
    pub fn sample() -> Self {
        Self::from_toml(SAMPLE).expect("the shipped sample file is well formed")
    }

    /// A fake over recorded data of the same TOML shape.
    ///
    /// # Errors
    /// [`DataProblem`]: the text is not readable, or a value in it is not valid.
    pub fn from_toml(text: &str) -> Result<Self, DataProblem> {
        let Loaded {
            attribution,
            dns,
            entries,
            pages,
        } = load(text)?;
        Ok(Self {
            attribution,
            dns,
            entries,
            pages,
            cache: RefCell::new(HashMap::new()),
            sent: RefCell::new(Vec::new()),
            calls: Cell::new(0),
            offline: Cell::new(false),
        })
    }

    /// Cuts the network (or restores it): offline, only cached answers are served.
    pub fn set_offline(&self, offline: bool) {
        self.offline.set(offline);
    }

    /// How many requests went to the "network" so far (one per hop).
    #[must_use]
    pub fn network_calls(&self) -> usize {
        self.calls.get()
    }

    /// The names of the headers of every request sent so far.
    #[must_use]
    pub fn sent_headers(&self) -> Vec<HeaderName> {
        self.sent.borrow().clone()
    }

    fn record_request(&self) {
        self.calls.set(self.calls.get() + 1);
        if let Ok(name) = HeaderName::parse(USER_AGENT) {
            self.sent.borrow_mut().push(name);
        }
    }

    fn cached_answer(&self, key: &(SourceRef, String), now: Utc) -> Option<Fetched> {
        let cache = self.cache.borrow();
        let kept = cache.get(key)?;
        let age = kept.age(now);
        let served = if kept.fetched.cache().holds_at(now) {
            Served::Cache { age }
        } else if self.offline.get() {
            Served::Offline { age }
        } else {
            return None;
        };
        Some(kept.fetched.clone().served_as(served))
    }

    fn walk(&self, recorded: &RecordedEntry, ctl: &Ctl) -> Result<Answer, FetchRefusal> {
        let rule = recorded.sheet.rule();
        let mut url = recorded.start.clone();
        for _ in 0..=MAX_REDIRECTS {
            rule.check(&url, |host| self.dns.get(host).cloned().unwrap_or_default())?;
            self.record_request();
            match self.pages.get(&url) {
                None => return Err(FetchRefusal::Unknown),
                Some(Reply::Redirect(next)) => url.clone_from(next),
                Some(Reply::Answer(answer)) => {
                    let cap = recorded.sheet.time_cap_under(ctl.time_cap());
                    if answer.took > cap.duration() {
                        return Err(FetchRefusal::TooSlow);
                    }
                    return Ok(answer.clone());
                }
            }
        }
        Err(FetchRefusal::Redirect)
    }

    fn fresh(
        &self,
        answer: &Answer,
        recorded: &RecordedEntry,
        cap: ByteCap,
        now: Utc,
    ) -> Result<Fetched, FetchRefusal> {
        let kept = answer.expires.max(recorded.sheet.expires_min());
        let millis = i64::try_from(kept.as_millis()).unwrap_or(i64::MAX);
        let expires = Utc::from_millis(now.millis().saturating_add(millis));
        Fetched::new(
            answer.body.clone(),
            cap,
            answer.media.clone(),
            CacheFacts::until(expires, answer.etag.clone()),
            self.attribution.clone(),
            Served::Network,
        )
    }
}

#[async_trait(?Send)]
impl Fetch for FakeFetch {
    async fn fetch(
        &self,
        entry: &SourceRef,
        params: &SourceParams,
        ctl: &Ctl,
    ) -> Result<Fetched, FetchRefusal> {
        let recorded = self.entries.get(entry).ok_or(FetchRefusal::Unknown)?;
        recorded.sheet.check()?;
        if let LimiterHint::NotYet { .. } = ctl.limiter() {
            return Err(FetchRefusal::Limited);
        }
        let cap = recorded.sheet.size_cap_under(ctl.size_cap());
        // The range is held to the cap before anything goes out: a range longer than the cap is never asked.
        if params
            .byte_range()
            .is_some_and(|r| r.length() > cap.bytes() as u64)
        {
            return Err(FetchRefusal::TooBig);
        }
        let key = (entry.clone(), params.cache_key());
        if let Some(kept) = self.cached_answer(&key, ctl.now()) {
            return Ok(kept);
        }
        if self.offline.get() {
            return Err(FetchRefusal::Offline);
        }
        let mut answer = self.walk(recorded, ctl)?;
        if let Some(range) = params.byte_range() {
            answer.body = answer_range(&answer, range)?;
        }
        let fetched = self.fresh(&answer, recorded, cap, ctl.now())?;
        self.cache.borrow_mut().insert(
            key,
            Remembered {
                fetched: fetched.clone(),
                at: ctl.now(),
            },
        );
        Ok(fetched)
    }
}
