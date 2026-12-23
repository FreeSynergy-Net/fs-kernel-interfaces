//! The rows of the consent proof types.
//!
//! Pattern: Template Method (a fixed list of rows) - the types have no implementor, so the rows run against them.

use fs_kernel_types::contract_name::{CheckedName, CommandKey};
use fs_kernel_types::{BasicValue, ObjectId, PersonArt, PersonRef, Reference, SecretId, Utc};

use super::{Fault, Rows};
use crate::consent::{
    ArgPart, ArgsDigest, ConsentAsk, ConsentLifetime, ConsentRecord, ConsentRefusal, DigestError,
    ProofId, RunName, StepName,
};

const SECRET_VALUE: &str = "hunter2-secret-value";

fn word(text: &str) -> Option<CommandKey> {
    CommandKey::parse(text).ok()
}

fn digest(w: &str, v: &str, args: &[ArgPart<'_>]) -> Option<ArgsDigest> {
    ArgsDigest::of(&word(w)?, &semver::Version::parse(v).ok()?, args).ok()
}

fn secret(n: u8) -> SecretId {
    SecretId::new(ObjectId([n; 16]))
}

fn part<'a>(name: &'a str, tag: &'a str, value: &'a str) -> Option<ArgPart<'a>> {
    ArgPart::new(name, tag, value).ok()
}

fn record_and_ask() -> Option<(ConsentRecord, ConsentAsk)> {
    fixture(&ConsentLifetime::new(None, None))
}

pub(super) fn fixture(lifetime: &ConsentLifetime) -> Option<(ConsentRecord, ConsentAsk)> {
    let args = [part("target", "string", "prod")?];
    let version = semver::Version::parse("1.2.3").ok()?;
    let args_digest = digest("build.run", "1.2.3", &args)?;
    let record = ConsentRecord::issue(
        ProofId::from_bytes([7; 16]).ok()?,
        word("build.run")?,
        version.clone(),
        args_digest,
        RunName::parse("run-1").ok()?,
        StepName::parse("step-1").ok()?,
        4,
        PersonRef {
            id: Reference::parse("urn:uuid:00000000-0000-4000-8000-000000000001").ok()?,
            art: PersonArt::Person,
            abzug: None,
        },
        Utc::from_millis(1_000),
        lifetime,
    );
    let ask = ConsentAsk {
        word: word("build.run")?,
        version,
        args: args_digest,
        run: RunName::parse("run-1").ok()?,
        step: StepName::parse("step-1").ok()?,
        revision: 4,
    };
    Some((record, ask))
}

/// Rows of the digest: `digest-order`, `digest-value`, `digest-type`, `digest-word`, `digest-version`, `digest-duplicate`,
/// `digest-secret`, `digest-reserved`, `digest-equal`, `digest-print`.
fn digest_rows(rows: &mut Rows) {
    let (Some(a), Some(b)) = (part("a", "string", "1"), part("b", "int", "2")) else {
        rows.check(false, "digest-order", &"parts");
        return;
    };
    let base = digest("build.run", "1.0.0", &[a, b]);
    rows.check(
        base.is_some() && base == digest("build.run", "1.0.0", &[b, a]),
        "digest-order",
        &"order of the arguments changed the digest",
    );
    let changed = part("b", "int", "3").and_then(|c| digest("build.run", "1.0.0", &[a, c]));
    rows.check(
        changed.is_some() && changed != base,
        "digest-value",
        &"a changed value kept the digest",
    );
    let retyped = part("b", "string", "2").and_then(|c| digest("build.run", "1.0.0", &[a, c]));
    rows.check(
        retyped.is_some() && retyped != base,
        "digest-type",
        &"a changed type tag kept the digest",
    );
    rows.check(
        digest("build.other", "1.0.0", &[a, b]) != base,
        "digest-word",
        &"another word kept the digest",
    );
    rows.check(
        digest("build.run", "1.0.1", &[a, b]) != base,
        "digest-version",
        &"another version kept the digest",
    );
    rows.check(
        word("build.run").is_some_and(|w| {
            ArgsDigest::of(&w, &semver::Version::new(1, 0, 0), &[a, a])
                == Err(DigestError::DuplicateName)
        }),
        "digest-duplicate",
        &"a duplicate name was taken",
    );
    let one = digest("build.run", "1.0.0", &[ArgPart::secret("key", &secret(1))]);
    let same_ref = digest("build.run", "1.0.0", &[ArgPart::secret("key", &secret(1))]);
    let other_ref = digest("build.run", "1.0.0", &[ArgPart::secret("key", &secret(2))]);
    let as_plain = part("key", "string", "00000000-0000-0000-0000-000000000001")
        .and_then(|p| digest("build.run", "1.0.0", &[p]));
    rows.check(
        one.is_some() && one == same_ref && one != other_ref && one != as_plain,
        "digest-secret",
        &"a secret is bound by its reference only",
    );
    rows.check(
        ArgPart::new("key", "secret", SECRET_VALUE) == Err(DigestError::ReservedTag),
        "digest-reserved",
        &"a plain argument took the secret tag",
    );
    // Boundary: "ab"+"c" must not collide with "a"+"bc".
    let split_one = part("ab", "string", "c").and_then(|p| digest("build.run", "1.0.0", &[p]));
    let split_two = part("a", "string", "bc").and_then(|p| digest("build.run", "1.0.0", &[p]));
    rows.check(
        split_one.is_some() && split_one != split_two,
        "digest-boundary",
        &"two splits of the same text collided",
    );
    rows.check(
        base.is_some_and(|d| d == base.unwrap_or(d)),
        "digest-equal",
        &"a digest differs from itself",
    );
    let printed = base.map(|d| format!("{d:?} {d}")).unwrap_or_default();
    rows.check(
        !printed.is_empty() && printed.len() < 48,
        "digest-print",
        &"the digest prints more than a short prefix",
    );
}

/// Rows of `matches`: `matches-ok`, `matches-revision`, `matches-word`, `matches-version`, `matches-step`, `matches-run`,
/// `matches-args`, `matches-expired`, `matches-expiry-edge`, `matches-print`, `record-lifetime-cap`.
fn matches_rows(rows: &mut Rows) {
    let Some((record, ask)) = record_and_ask() else {
        rows.check(false, "matches-ok", &"fixture");
        return;
    };
    let now = Utc::from_millis(2_000);
    rows.check(
        record.matches(&ask, now).is_ok(),
        "matches-ok",
        &"a fitting ask was refused",
    );
    let mismatch = Err(ConsentRefusal::Mismatch);
    let mut other = ask.clone();
    other.revision = 5;
    rows.check(
        record.matches(&other, now) == mismatch,
        "matches-revision",
        &"revision",
    );
    let mut other = ask.clone();
    if let Some(w) = word("build.other") {
        other.word = w;
    }
    rows.check(
        record.matches(&other, now) == mismatch,
        "matches-word",
        &"word",
    );
    let mut other = ask.clone();
    other.version = semver::Version::new(1, 2, 4);
    rows.check(
        record.matches(&other, now) == mismatch,
        "matches-version",
        &"version",
    );
    let mut other = ask.clone();
    if let Ok(s) = StepName::parse("step-2") {
        other.step = s;
    }
    rows.check(
        record.matches(&other, now) == mismatch,
        "matches-step",
        &"step",
    );
    let mut other = ask.clone();
    if let Ok(r) = RunName::parse("run-2") {
        other.run = r;
    }
    rows.check(
        record.matches(&other, now) == mismatch,
        "matches-run",
        &"run",
    );
    let mut other = ask.clone();
    if let Some(d) =
        part("target", "string", "test").and_then(|p| digest("build.run", "1.2.3", &[p]))
    {
        other.args = d;
    }
    rows.check(
        record.matches(&other, now) == mismatch,
        "matches-args",
        &"args",
    );
    rows.check(
        record.matches(&ask, Utc::from_millis(700_000)) == Err(ConsentRefusal::Expired),
        "matches-expired",
        &"a late ask was taken",
    );
    rows.check(
        record.matches(&ask, record.expires()) == Err(ConsentRefusal::Expired)
            && record
                .matches(&ask, Utc::from_millis(record.expires().millis() - 1))
                .is_ok(),
        "matches-expiry-edge",
        &"the expiry instant is not exclusive",
    );
    let shown = format!("{record:?} {record} {} {:?}", record.id(), record.id());
    rows.check(
        !shown.contains("prod") && !shown.contains("0707070707070707"),
        "matches-print",
        &"record or id prints an argument or the full id",
    );
    let codes = [
        (ConsentRefusal::Missing, "consent-missing"),
        (ConsentRefusal::Mismatch, "consent-mismatch"),
        (ConsentRefusal::Spent, "consent-spent"),
        (ConsentRefusal::Expired, "consent-expired"),
        (ConsentRefusal::Standing, "consent-standing"),
    ];
    for (refusal, code) in codes {
        rows.check(
            refusal.code() == code && refusal.to_string() == code,
            "refusal-code",
            &code,
        );
    }
}

/// Rows of the consent proof types (`digest-*`, `matches-*`, `refusal-code`, `lifetime-*`, `proof-id-zero`); see the three
/// helpers for the single rows. The types have no implementor, so the rows run against them.
#[must_use]
pub fn check_consent() -> Vec<Fault> {
    let mut rows = Rows::default();
    digest_rows(&mut rows);
    matches_rows(&mut rows);
    super::consent_lifetime::lifetime_rows(&mut rows);
    rows.0
}
