//! The fake answers from its recording.

mod common;

use std::time::Duration;

use common::{ctl, entry, now};
use fs_kernel_connection::fake::{DataProblem, FakeFetch};
use fs_kernel_connection::{Fetch, FetchRefusal, LimiterHint, Served, SourceParams};
use fs_kernel_types::Utc;

fn t(secs: i64) -> Utc {
    Utc::from_millis(1_800_000_000_000 + secs * 1000)
}

fn get(
    fake: &FakeFetch,
    name: &str,
    at: Utc,
) -> Result<fs_kernel_connection::Fetched, FetchRefusal> {
    now(fake.fetch(&entry(name), &SourceParams::none(), &ctl(at)))
}

#[test]
fn it_answers_bytes_media_attribution_and_cache_facts() {
    let fake = FakeFetch::sample();
    let fetched = get(&fake, "sample.ok", t(0)).unwrap();
    assert_eq!(fetched.bytes(), b"hello");
    assert_eq!(fetched.media().as_str(), "text/plain");
    assert_eq!(fetched.attribution().as_str(), "attribution.sample-source");
    assert_eq!(
        fetched
            .cache()
            .etag()
            .map(fs_kernel_connection::Etag::as_str),
        Some("\"v1\"")
    );
    assert!(fetched.cache().holds_at(t(3599)) && !fetched.cache().holds_at(t(3600)));
    assert_eq!(fetched.served(), Served::Network);
}

#[test]
fn a_second_call_before_expires_is_served_from_the_cache_with_its_age() {
    let fake = FakeFetch::sample();
    get(&fake, "sample.expiring", t(0)).unwrap();
    let calls = fake.network_calls();
    let again = get(&fake, "sample.expiring", t(100)).unwrap();
    assert_eq!(
        again.served(),
        Served::Cache {
            age: Duration::from_secs(100)
        }
    );
    assert_eq!(fake.network_calls(), calls);
    get(&fake, "sample.expiring", t(601)).unwrap();
    assert_eq!(fake.network_calls(), calls + 1);
}

#[test]
fn offline_gives_the_old_answer_with_its_age_or_a_refusal_never_a_silent_one() {
    let fake = FakeFetch::sample();
    get(&fake, "sample.expiring", t(0)).unwrap();
    fake.set_offline(true);
    let old = get(&fake, "sample.expiring", t(10_000)).unwrap();
    assert_eq!(
        old.served(),
        Served::Offline {
            age: Duration::from_secs(10_000)
        }
    );
    assert_eq!(
        get(&fake, "sample.ok", t(0)).unwrap_err(),
        FetchRefusal::Offline
    );
}

#[test]
fn it_refuses_with_the_named_word() {
    let fake = FakeFetch::sample();
    let word = |name: &str| get(&fake, name, t(0)).unwrap_err();
    assert_eq!(word("sample.redirect-off-list"), FetchRefusal::OffList);
    assert_eq!(word("sample.redirect-http"), FetchRefusal::NotHttps);
    assert_eq!(word("sample.private"), FetchRefusal::Private);
    assert_eq!(word("sample.mixed"), FetchRefusal::Private);
    assert_eq!(word("sample.link-local"), FetchRefusal::Private);
    assert_eq!(word("sample.http-endpoint"), FetchRefusal::NotHttps);
    assert_eq!(word("sample.oversize"), FetchRefusal::TooBig);
    assert_eq!(word("sample.slow"), FetchRefusal::TooSlow);
    assert_eq!(
        word("sample.credentialed"),
        FetchRefusal::NoCredentialAllowed
    );
    assert_eq!(word("sample.backslash"), FetchRefusal::Unknown);
    assert_eq!(word("sample.percent-host"), FetchRefusal::OffList);
    assert_eq!(word("sample.idna-host"), FetchRefusal::Unknown);
    assert_eq!(word("sample.trailing-dot"), FetchRefusal::Unknown);
    assert_eq!(word("sample.unresolved"), FetchRefusal::Unresolved);
    assert_eq!(word("sample.local-nat64"), FetchRefusal::Private);
    assert_eq!(word("sample.relay-anycast"), FetchRefusal::Private);
    assert_eq!(word("sample.nobody"), FetchRefusal::Unknown);
}

#[test]
fn the_limiter_says_not_yet_and_nothing_goes_out() {
    let fake = FakeFetch::sample();
    let ctl = ctl(t(0)).limited_by(LimiterHint::NotYet { until: t(30) });
    let answer = now(fake.fetch(&entry("sample.ok"), &SourceParams::none(), &ctl));
    assert_eq!(answer.unwrap_err(), FetchRefusal::Limited);
    assert_eq!(fake.network_calls(), 0);
}

#[test]
fn the_caller_can_only_tighten_the_caps() {
    let fake = FakeFetch::sample();
    let tight = fs_kernel_connection::Ctl::new(
        t(0),
        fs_kernel_connection::ByteCap::new(3).unwrap(),
        fs_kernel_connection::TimeCap::new(Duration::from_secs(10)).unwrap(),
    );
    let answer = now(fake.fetch(&entry("sample.ok"), &SourceParams::none(), &tight));
    assert_eq!(answer.unwrap_err(), FetchRefusal::TooBig);
}

#[test]
fn it_reads_other_data_of_the_same_shape_and_refuses_bad_data() {
    assert_eq!(
        FakeFetch::from_toml("not toml {").unwrap_err(),
        DataProblem::NotReadable
    );
    let bad = "attribution = \"a.b\"\n[[entry]]\nname = \"x\"\nhosts = [\"*.example.org\"]\nstart = \"https://a.example.org/\"\nsize_cap = 1\ntime_cap_ms = 1\nexpires_min_secs = 1\n";
    assert_eq!(
        FakeFetch::from_toml(bad).unwrap_err(),
        DataProblem::BadValue
    );
}

#[test]
fn it_answers_ranges_and_refuses_bad_ones() {
    use fs_kernel_connection::{ByteRange, ParamMember};
    let fake = FakeFetch::sample();
    let ask = |name: &str, start: u64, len: u64| {
        let range = ParamMember::Range(ByteRange::new(start, len).unwrap());
        let params = SourceParams::none().with(range).unwrap();
        now(fake.fetch(&entry(name), &params, &ctl(t(0))))
    };
    assert_eq!(ask("sample.ranged", 95, 20).unwrap().bytes(), b"56789");
    assert_eq!(ask("sample.ranged", 0, 3).unwrap().bytes(), b"012");
    assert_eq!(
        ask("sample.ranged", 100, 1).unwrap_err(),
        FetchRefusal::RangeNotSatisfiable
    );
    assert_eq!(
        ask("sample.range-ignored", 0, 3).unwrap_err(),
        FetchRefusal::BadRange
    );
    assert_eq!(
        ask("sample.range-short", 0, 3).unwrap_err(),
        FetchRefusal::BadRange
    );
    assert_eq!(
        ask("sample.range-mismatch", 0, 3).unwrap_err(),
        FetchRefusal::BadRange
    );
    assert_eq!(
        ask("sample.ranged", 0, 2000).unwrap_err(),
        FetchRefusal::TooBig
    );
}
