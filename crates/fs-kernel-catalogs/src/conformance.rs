//! Conformance rules of `catalogs`, run against every [`Exchange`] and every [`Catalog`] object.
//!
//! Pattern: Template method (a fixed list of rules, each one checked against the object under test).
//!
//! The rule: the proof is tied to the bytes. The same bytes with a [`Vouched`] given for another file are refused with
//! [`CatalogError::NotVouched`] and nothing of them is read; with their own proof they are taken (so an object that
//! refuses everything does not pass). The other direction too: changed bytes with the proof of the unchanged file are
//! refused the same way, so an object that never measures the bytes does not pass. The caller gives the bytes and the
//! hashes: this crate measures nothing.
//!
//! Test equipment: only with the cargo feature `conformance` (off by default; adapters turn it on in their
//! dev-dependencies), because it makes a [`Vouched`] for a hash the caller names.
//!
//! It follows the ROWS, not semver: a new row is meant to break every fixture.

mod offers;
pub use offers::*;

use fs_kernel_signing::Digest;

use crate::registry::Keyed;
use crate::{
    Catalog, CatalogError, Exchange, Fetched, FileName, Page, ProofFault, Proofs, SourceTrust,
    TrustRefusal, Vouched,
};

/// A readable file of the format under test.
#[derive(Debug, Clone)]
pub struct Sample<'a> {
    /// The bytes; at least one entry.
    pub bytes: &'a [u8],
    /// Their SHA-256.
    pub digest: Digest,
    /// Other bytes, e.g. `bytes` with one byte changed.
    pub tampered: &'a [u8],
    /// The SHA-256 of some other file.
    pub other: Digest,
}

/// The failed rules of a run; empty `failures` means conformant.
#[derive(Debug, Default)]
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

/// The only maker of a [`Vouched`] here, and only for these rules: it is private and never in a registry.
struct Bench;

impl Keyed for Bench {
    fn key(&self) -> &'static str {
        "conformance"
    }
}

impl SourceTrust for Bench {
    fn check(&self, _: &Fetched<'_>) -> Result<Vouched, TrustRefusal> {
        Err(TrustRefusal::NoRoot)
    }
}

fn proof(digest: &Digest) -> Vouched {
    Vouched::by(&Bench, 1, digest.clone())
}

/// The rules for one format.
#[must_use]
pub fn run_exchange(format: &dyn Exchange, sample: &Sample<'_>) -> Report {
    let mut report = Report::default();
    let foreign = format.read(sample.bytes, &proof(&sample.other));
    report.check(
        matches!(foreign, Err(CatalogError::NotVouched)),
        "read: a proof of another file is refused with NotVouched",
    );
    let tampered = format.read(sample.tampered, &proof(&sample.digest));
    report.check(
        matches!(tampered, Err(CatalogError::NotVouched)),
        "read: changed bytes are refused with NotVouched",
    );
    let own = format.read(sample.bytes, &proof(&sample.digest));
    report.check(
        own.is_ok_and(|r| !r.entries.is_empty()),
        "read: the vouched bytes give entries",
    );
    report
}

/// The rules for one catalog; `format` reads the sample, `catalog` is empty.
#[must_use]
pub fn run_catalog(
    catalog: &mut dyn Catalog,
    format: &dyn Exchange,
    sample: &Sample<'_>,
) -> Report {
    let mut report = Report::default();
    let foreign = catalog.import(format, sample.bytes, &proof(&sample.other));
    report.check(
        matches!(foreign, Err(CatalogError::NotVouched)),
        "import: a proof of another file is refused with NotVouched",
    );
    report.check(
        count(catalog) == Some(0),
        "import: a refused file leaves nothing in the catalog",
    );
    let tampered = catalog.import(format, sample.tampered, &proof(&sample.digest));
    report.check(
        matches!(tampered, Err(CatalogError::NotVouched)),
        "import: changed bytes are refused with NotVouched",
    );
    report.check(
        count(catalog) == Some(0),
        "import: changed bytes leave nothing in the catalog",
    );
    let own = catalog.import(format, sample.bytes, &proof(&sample.digest));
    report.check(
        own.is_ok() && count(catalog).is_some_and(|n| n > 0),
        "import: the vouched bytes are taken",
    );
    report
}

fn count(catalog: &dyn Catalog) -> Option<usize> {
    let page = Page {
        cursor: None,
        limit: usize::MAX,
    };
    catalog.list(&page).ok().map(|l| l.entries.len())
}

/// The rules for what a delivery hands out beside a catalog file ([`Proofs`]); every delivery runs them.
/// `present` is a file the source has, with its bytes (not empty); `absent` is a name the source does not have.
/// NOT checked here, because it needs the delivery's own place: a link that points out of the place is refused, and
/// the budget of one fetch. Each delivery tests those itself.
#[must_use]
pub fn run_proofs(proofs: &dyn Proofs, present: (&FileName, &[u8]), absent: &FileName) -> Report {
    let mut report = Report::default();
    let (name, bytes) = present;
    let whole = proofs.proof(name, bytes.len());
    report.check(
        whole
            .as_ref()
            .is_ok_and(|got| got.as_deref() == Some(bytes)),
        "a file within the limit is handed over as it is",
    );
    report.check(
        proofs.proof(name, bytes.len()) == whole,
        "the same name asked twice gives the same bytes",
    );
    report.check(
        proofs.proof(name, bytes.len().saturating_sub(1)) == Err(ProofFault::TooLarge),
        "a file larger than the limit is TooLarge: not cut, and not `no such file`",
    );
    report.check(
        proofs.proof(absent, usize::MAX) == Ok(None),
        "a name the source does not have is `None`",
    );
    report
}

/// The rules of a [`VersionOrder`](crate::software::VersionOrder) as requirements use it. `low` and `high` are two
/// releases the order under test must be able to place, `low` being the older one.
///
/// `unreadable` are release texts the order under test CANNOT read. Empty means "my standard orders every text" - an
/// order that passes an empty list says so in its own doc. For each of them the order must say so itself:
/// [`VersionOrder::place`](crate::software::VersionOrder::place) is `None` in both directions, and none of the six
/// comparisons is fulfilled. This is the rule that catches an order whose `compare` falls back to something for such a
/// text and that forgot to override `place` (the default believes `compare`: fail open).
///
/// Rules: the two are placed and the order is turned round when the arguments are; each of the six comparisons of
/// the standard holds exactly where it must (low, equal, high); a requirement without a release is fulfilled by
/// both; and with an order that cannot place (a test object here), NO comparison is fulfilled - `ne` included.
#[must_use]
pub fn run_order(
    order: &dyn crate::software::VersionOrder,
    name: &crate::software::PackageName,
    low: &crate::software::Release,
    high: &crate::software::Release,
    unreadable: &[crate::software::Release],
) -> Report {
    use crate::software::{Compare, Requirement};
    use std::cmp::Ordering::{Equal, Greater, Less};

    let mut report = Report::default();
    report.check(
        order.place(low, high) == Some(Less),
        "the older release is placed before the newer one",
    );
    report.check(
        order.place(high, low) == Some(Greater),
        "turned round, the newer one is placed after",
    );
    report.check(
        order.place(low, low) == Some(Equal),
        "a release is equal to itself",
    );
    report.check(
        order.place(low, high) == Some(order.compare(low, high)),
        "place and compare agree where the order can tell",
    );
    // (comparison, fulfilled by an older installed release, by the same, by a newer one) against `required`.
    let table = [
        (Compare::Eq, false, true, false),
        (Compare::Ne, true, false, true),
        (Compare::Lt, true, false, false),
        (Compare::Gt, false, false, true),
        (Compare::Le, true, true, false),
        (Compare::Ge, false, true, true),
    ];
    for (compare, by_older, by_same, by_newer) in table {
        let word = compare.as_str();
        let above = Requirement::of(name.clone(), compare, high.clone());
        let below = Requirement::of(name.clone(), compare, low.clone());
        report.check(
            above.met_by(low, order) == by_older,
            &format!("{word}: an older installed release"),
        );
        report.check(
            above.met_by(high, order) == by_same,
            &format!("{word}: the same installed release"),
        );
        report.check(
            below.met_by(high, order) == by_newer,
            &format!("{word}: a newer installed release"),
        );
        report.check(
            Compare::parse(word) == Some(compare),
            &format!("{word}: the word of the standard reads back"),
        );
        report.check(
            !above.met_by(low, &Unplaced),
            &format!("{word}: not fulfilled when the order cannot place"),
        );
        report.check(
            !above.met_by(high, &Unplaced),
            &format!("{word}: not fulfilled when the order cannot place (same text)"),
        );
    }
    for odd in unreadable {
        let text = odd.as_str();
        report.check(
            order.place(odd, low).is_none() && order.place(low, odd).is_none(),
            &format!("{text}: the order says itself that it cannot place it (both ways)"),
        );
        for (compare, ..) in table {
            let wanted = Requirement::of(name.clone(), compare, low.clone());
            let turned = Requirement::of(name.clone(), compare, odd.clone());
            report.check(
                !wanted.met_by(odd, order) && !turned.met_by(low, order),
                &format!("{text}: {} is not fulfilled", compare.as_str()),
            );
        }
    }
    let any = Requirement::any(name.clone());
    report.check(
        any.met_by(low, order) && any.met_by(high, order),
        "without a release every installed one fulfils",
    );
    report
}

/// An order that can place nothing: the fail-closed side of [`run_order`].
struct Unplaced;

impl Keyed for Unplaced {
    fn key(&self) -> &'static str {
        "conformance-unplaced"
    }
}

impl crate::software::VersionOrder for Unplaced {
    fn compare(
        &self,
        _: &crate::software::Release,
        _: &crate::software::Release,
    ) -> std::cmp::Ordering {
        std::cmp::Ordering::Equal
    }

    fn place(
        &self,
        _: &crate::software::Release,
        _: &crate::software::Release,
    ) -> Option<std::cmp::Ordering> {
        None
    }
}
