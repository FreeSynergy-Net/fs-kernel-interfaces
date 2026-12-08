//! Conformance rules for [`Sniffer`] objects, run by every adapter over a detection crate.
//!
//! Pattern: Template method (a fixed list of rules against the object under test). Test equipment: only with the
//! cargo feature `conformance`.
//!
//! It follows the ROWS, not semver: a new row is meant to break every fixture.

use crate::{Evidence, HEAD_LIMIT, MediaType, Sample, Sniffer};

/// A thing the sniffer under test must recognise from its bytes.
#[derive(Debug, Clone)]
pub struct Known<'a> {
    /// The first bytes of a real file of the type.
    pub head: &'a [u8],
    /// The type the sniffer must name with [`Evidence::Content`].
    pub media_type: MediaType,
}

/// Bytes that prove only a general type: the sniffer under test may name nothing more special from them.
#[derive(Debug, Clone)]
pub struct General<'a> {
    /// The first bytes (plain words, an archive without a telling first entry).
    pub head: &'a [u8],
    /// A name that tempts (`notes.md`): it must not turn into content evidence.
    pub name: &'a str,
    /// The only types a content answer may name for these bytes (`text/plain`).
    pub at_most: Vec<MediaType>,
}

/// What a run found.
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct Report {
    /// Rules that failed.
    pub failures: Vec<String>,
    /// How many checks ran.
    pub checked: usize,
}

impl Report {
    fn check(&mut self, holds: bool, rule: &str) {
        self.checked += 1;
        if !holds {
            self.failures.push(rule.to_owned());
        }
    }
}

/// The rules of a sniffer that reads bytes. `known` are files it must recognise (may be empty for a sniffer that only
/// reads names; then only the general rules run).
///
/// Rules: the same sample gives the same answer twice; an empty sample gives no content answer; every answer carries
/// the sniffer's own key; a known file is named with content evidence; a claim or a name alone never turns into
/// content evidence; bytes beyond [`HEAD_LIMIT`] do not change the answer; for `general` bytes (plain words under a
/// tempting name) a content answer names no more special type than the bytes prove.
///
/// # Panics
/// Never: the one text it reads as a media type is a fixed, valid one.
#[must_use]
pub fn run_sniffer(sniffer: &dyn Sniffer, known: &[Known<'_>], general: &[General<'_>]) -> Report {
    let mut report = Report::default();
    let empty = Sample::new(&[]);
    report.check(
        sniffer
            .sniff(&empty)
            .iter()
            .all(|c| c.evidence != Evidence::Content),
        "an empty sample gives no content answer",
    );
    let lie = MediaType::new("application/pdf").expect("a media type");
    let claimed = Sample::new(&[]).named("report.pdf").claimed(&lie);
    report.check(
        sniffer
            .sniff(&claimed)
            .iter()
            .all(|c| c.evidence != Evidence::Content),
        "a claim and a name without bytes never become content evidence",
    );
    for one in known {
        let sample = Sample::new(one.head);
        let first = sniffer.sniff(&sample);
        let name = one.media_type.as_str();
        report.check(
            first == sniffer.sniff(&sample),
            &format!("{name}: the same sample, the same answer"),
        );
        report.check(
            first.iter().all(|c| c.by == sniffer.key()),
            &format!("{name}: every answer carries the sniffer's key"),
        );
        report.check(
            first
                .iter()
                .any(|c| c.media_type == one.media_type && c.evidence == Evidence::Content),
            &format!("{name}: recognised from its bytes"),
        );
        let mut long = one.head.to_vec();
        long.resize(HEAD_LIMIT.max(long.len()), 0);
        let at_limit = sniffer.sniff(&Sample::new(&long));
        long.extend_from_slice(b"%PDF-1.7 MZ PK\x03\x04 beyond the limit");
        report.check(
            at_limit == sniffer.sniff(&Sample::new(&long)),
            &format!("{name}: bytes beyond the limit do not change the answer"),
        );
    }
    for one in general {
        let answers = sniffer.sniff(&Sample::new(one.head).named(one.name));
        report.check(
            answers
                .iter()
                .all(|c| c.evidence != Evidence::Content || one.at_most.contains(&c.media_type)),
            &format!(
                "{}: a content answer names no more special type than the bytes prove",
                one.name
            ),
        );
    }
    report
}
