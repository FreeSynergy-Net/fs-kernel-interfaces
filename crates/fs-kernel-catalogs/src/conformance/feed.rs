//! Conformance rows of the source contract: `feed.*`.
//!
//! Pattern: Template method - a fixed list of checks against a feed the fixture builds; the fixture changes the place
//! (writes, breaks, deletes), the kit scans and looks. The floors are checked here, so every kind inherits them.

use fs_kernel_fixture_kit::Report;

use fs_kernel_decision::ReasonCode;

use crate::registry::Keyed;
use crate::{
    Catalog, CatalogError, CatalogKind, EntryId, Exchange, FeedRound, Grants, ImportNotice,
    KeptLastGood, PERMIT_PROFILE, PLACE_OUTSIDE, PlaceName, Source, SourceFeed, attach,
};

/// Pattern: Strategy - one feed over a place of its own, as the kit sees it. Each `put_*` changes the place; names are
/// file names inside it, chosen by the kit.
pub trait FeedFixture {
    /// The feed over a place of the person or the install.
    fn feed(&self) -> &dyn SourceFeed;

    /// The kind the feed is attached to.
    fn kind(&self) -> &dyn CatalogKind;

    /// A valid file `name`; the id of the object it makes.
    fn put_good(&mut self, name: &PlaceName) -> EntryId;

    /// `name` becomes an invalid file.
    fn put_broken(&mut self, name: &PlaceName);

    /// A file that fails half way (its first object is fine, a later one is not); the id of the first object, which
    /// must NOT appear.
    fn put_half(&mut self, name: &PlaceName) -> EntryId;

    /// A file that is a permit profile.
    fn put_permit(&mut self, name: &PlaceName);

    /// The file `name` is deleted.
    fn remove(&mut self, name: &PlaceName);

    /// Builds a feed over a place outside the person's and the install's; the answer must be a refusal.
    ///
    /// # Errors
    /// The notice of the refusal ([`PLACE_OUTSIDE`]).
    fn outside(&mut self) -> Result<Box<dyn SourceFeed>, ImportNotice>;
}

fn place(text: &str) -> PlaceName {
    PlaceName::parse(text).expect("a place")
}

fn refused(round: &FeedRound, at: &PlaceName) -> Option<KeptLastGood> {
    round.notices.iter().find_map(|n| match n {
        ImportNotice::Refused { place, kept, .. } if place == at => Some(*kept),
        _ => None,
    })
}

fn refused_code(round: &FeedRound, at: &PlaceName) -> Option<ReasonCode> {
    round.notices.iter().find_map(|n| match n {
        ImportNotice::Refused { place, code, .. } if place == at => Some(code.clone()),
        _ => None,
    })
}

/// A kind that says nothing about what it grants, so it keeps the fail-closed default ([`Grants::Something`]).
struct Unspoken;

impl Keyed for Unspoken {
    fn key(&self) -> &'static str {
        "unspoken"
    }
}

#[allow(clippy::unnecessary_literal_bound)]
impl CatalogKind for Unspoken {
    fn standard(&self) -> &str {
        "kit stub"
    }
    fn open(&self, _: Vec<Source>) -> Result<Box<dyn Catalog>, CatalogError> {
        Err(CatalogError::Failed(String::new()))
    }
    fn exchanges(&self) -> Vec<Box<dyn Exchange>> {
        Vec::new()
    }
}

/// The rows of every feed:
/// `feed.bad-file-keeps-last-good`, `feed.removed-file-is-an-event`, `feed.no-half-load`, `feed.no-widening`,
/// `feed.no-permit-import`, `feed.place-outside-refused`, `feed.scan-is-idempotent`.
#[must_use]
pub fn run_feed(fixture: &mut dyn FeedFixture) -> Report {
    let mut report = Report::default();

    let a = place("a.toml");
    let id = fixture.put_good(&a);
    let first = fixture.feed().scan();
    report.ensure(first.delta.added.contains(&id), "feed.scan-sees-a-new-file");
    fixture.put_broken(&a);
    let second = fixture.feed().scan();
    report.ensure(
        refused(&second, &a) == Some(KeptLastGood::Kept)
            && !second.delta.removed.contains(&id)
            && !second.delta.added.contains(&id),
        "feed.bad-file-keeps-last-good",
    );

    let b = place("b.toml");
    let gone = fixture.put_good(&b);
    fixture.feed().scan();
    fixture.remove(&b);
    let third = fixture.feed().scan();
    report.ensure(
        third.delta.removed.contains(&gone)
            && third.notices.iter().any(|n| {
                matches!(n, ImportNotice::Removed { place, entry } if *place == b && *entry == gone)
            }),
        "feed.removed-file-is-an-event",
    );

    let c = place("c.toml");
    let half = fixture.put_half(&c);
    let fourth = fixture.feed().scan();
    report.ensure(
        !fourth.delta.added.contains(&half)
            && !fourth.delta.changed.contains(&half)
            && refused(&fourth, &c) == Some(KeptLastGood::NothingBefore),
        "feed.no-half-load",
    );

    // Floor 1: against the kind of the fixture, and against a kit-own kind that keeps the default `grants()` (so the
    // check does not depend on what the fixture's kind says): the door AND the feed's own check both say Widening.
    let door = attach(fixture.feed(), fixture.kind());
    let nothing = matches!(fixture.kind().grants(), Grants::Nothing);
    let widens =
        |answer: &Result<(), ImportNotice>| matches!(answer, Err(ImportNotice::Widening { .. }));
    report.ensure(
        (if nothing { door.is_ok() } else { widens(&door) })
            && widens(&attach(fixture.feed(), &Unspoken))
            && widens(&fixture.feed().attach_to(&Unspoken)),
        "feed.no-widening",
    );

    let p = place("p.toml");
    fixture.put_permit(&p);
    let fifth = fixture.feed().scan();
    report.ensure(
        fifth.delta.added.is_empty()
            && fifth.delta.changed.is_empty()
            && refused_code(&fifth, &p).is_some_and(|code| code == PERMIT_PROFILE),
        "feed.no-permit-import",
    );

    report.ensure(
        matches!(
            fixture.outside(),
            Err(ImportNotice::Refused { ref code, .. }) if *code == PLACE_OUTSIDE
        ),
        "feed.place-outside-refused",
    );

    fixture.put_good(&place("z.toml"));
    fixture.feed().scan();
    let again = fixture.feed().scan();
    report.ensure(again.delta.is_empty(), "feed.scan-is-idempotent");
    report
}
