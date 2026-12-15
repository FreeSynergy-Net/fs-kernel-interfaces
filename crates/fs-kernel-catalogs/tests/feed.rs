//! The source contract: a fake directory feed passes the kit, and each mutant is named by its row.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use fs_kernel_catalogs::conformance::{FeedFixture, run_feed};
use fs_kernel_catalogs::registry::Keyed;
use fs_kernel_catalogs::{
    Catalog, CatalogError, CatalogKind, Delta, EntryId, Exchange, FeedRound, FeedSink, Grants, ImportNotice,
    KeptLastGood, PERMIT_PROFILE, PLACE_OUTSIDE, PlaceName, Source, SourceFeed, SourceId,
};
use fs_kernel_decision::ReasonCode;
use fs_types::contract_name::CheckedName;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Flaw {
    None,
    DropsOnBad,
    SilentRemoval,
    HalfLoads,
    Widens,
    ImportsPermit,
    AcceptsOutside,
    NotIdempotent,
}

#[derive(Clone)]
enum File {
    Good(EntryId),
    Broken,
    Half(EntryId),
    Permit,
}

struct World {
    flaw: Flaw,
    files: BTreeMap<PlaceName, File>,
    known: BTreeMap<PlaceName, EntryId>,
}

struct Directory {
    world: Arc<Mutex<World>>,
    source: Source,
}

impl Keyed for Directory {
    fn key(&self) -> &'static str {
        "directory"
    }
}

fn notice(place: &PlaceName, word: &str, kept: KeptLastGood) -> ImportNotice {
    ImportNotice::Refused {
        place: place.clone(),
        code: ReasonCode::parse(word).expect("a code"),
        kept,
    }
}

impl SourceFeed for Directory {
    fn source(&self) -> &Source {
        &self.source
    }

    fn scan(&self) -> FeedRound {
        let mut w = self.world.lock().expect("world");
        let (mut delta, mut notices) = (Delta::default(), Vec::new());
        let files = w.files.clone();
        for (place, file) in &files {
            let had = w.known.contains_key(place);
            match file {
                File::Good(id) => load(&mut w, place, id, &mut delta),
                File::Permit if w.flaw == Flaw::ImportsPermit => {
                    load(&mut w, place, &EntryId("permit".into()), &mut delta);
                }
                File::Half(id) if w.flaw == Flaw::HalfLoads => load(&mut w, place, id, &mut delta),
                File::Broken if w.flaw == Flaw::DropsOnBad => {
                    if let Some(id) = w.known.remove(place) {
                        delta.removed.push(id);
                    }
                    notices.push(notice(place, "feed.broken", KeptLastGood::NothingBefore));
                }
                File::Permit => notices.push(notice(place, PERMIT_PROFILE.as_str(), KeptLastGood::NothingBefore)),
                File::Broken | File::Half(_) => {
                    let kept = if had { KeptLastGood::Kept } else { KeptLastGood::NothingBefore };
                    notices.push(notice(place, "feed.broken", kept));
                }
            }
        }
        let gone: Vec<PlaceName> = w.known.keys().filter(|p| !files.contains_key(*p)).cloned().collect();
        for place in gone {
            let entry = w.known.remove(&place).expect("known");
            delta.removed.push(entry.clone());
            if w.flaw != Flaw::SilentRemoval {
                notices.push(ImportNotice::Removed { place, entry });
            }
        }
        FeedRound::new(delta, notices)
    }

    fn watch(&self, _: &dyn FeedSink) -> Result<fs_kernel_catalogs::Watching, CatalogError> {
        Err(CatalogError::Failed(fs_kernel_catalogs::WATCH_NOT_SERVED.into()))
    }

    fn attach_to(&self, kind: &dyn CatalogKind) -> Result<(), ImportNotice> {
        if self.world.lock().expect("world").flaw == Flaw::Widens {
            return Ok(());
        }
        match kind.grants() {
            Grants::Nothing => Ok(()),
            _ => Err(ImportNotice::Widening { place: PlaceName::of_source(&self.source) }),
        }
    }
}

fn load(w: &mut World, place: &PlaceName, id: &EntryId, delta: &mut Delta) {
    match w.known.insert(place.clone(), id.clone()) {
        None => delta.added.push(id.clone()),
        Some(old) if old != *id => delta.changed.push(id.clone()),
        Some(_) if w.flaw == Flaw::NotIdempotent => delta.changed.push(id.clone()),
        Some(_) => {}
    }
}

struct Kind(Grants);

impl Keyed for Kind {
    fn key(&self) -> &'static str {
        "themes"
    }
}

impl CatalogKind for Kind {
    fn standard(&self) -> &str {
        "test"
    }

    fn open(&self, _: Vec<Source>) -> Result<Box<dyn Catalog>, CatalogError> {
        Err(CatalogError::Failed("not here".into()))
    }

    fn exchanges(&self) -> Vec<Box<dyn Exchange>> {
        Vec::new()
    }

    fn grants(&self) -> Grants {
        self.0
    }
}

struct Bench {
    world: Arc<Mutex<World>>,
    feed: Directory,
    kind: Kind,
}

fn source() -> Source {
    Source { id: SourceId("dir".into()), url: "/home/person/themes".into(), enabled: true, reference: false }
}

fn bench(flaw: Flaw, grants: Grants) -> Bench {
    let world = Arc::new(Mutex::new(World { flaw, files: BTreeMap::new(), known: BTreeMap::new() }));
    Bench { feed: Directory { world: Arc::clone(&world), source: source() }, world, kind: Kind(grants) }
}

impl Bench {
    fn put(&self, name: &PlaceName, file: File) {
        self.world.lock().expect("world").files.insert(name.clone(), file);
    }
}

impl FeedFixture for Bench {
    fn feed(&self) -> &dyn SourceFeed {
        &self.feed
    }

    fn kind(&self) -> &dyn CatalogKind {
        &self.kind
    }

    fn put_good(&mut self, name: &PlaceName) -> EntryId {
        let id = EntryId(format!("good:{name}"));
        self.put(name, File::Good(id.clone()));
        id
    }

    fn put_broken(&mut self, name: &PlaceName) {
        self.put(name, File::Broken);
    }

    fn put_half(&mut self, name: &PlaceName) -> EntryId {
        let id = EntryId(format!("half:{name}"));
        self.put(name, File::Half(id.clone()));
        id
    }

    fn put_permit(&mut self, name: &PlaceName) {
        self.put(name, File::Permit);
    }

    fn remove(&mut self, name: &PlaceName) {
        self.world.lock().expect("world").files.remove(name);
    }

    fn outside(&mut self) -> Result<Box<dyn SourceFeed>, ImportNotice> {
        let flaw = self.world.lock().expect("world").flaw;
        if flaw == Flaw::AcceptsOutside {
            return Ok(Box::new(Directory { world: Arc::clone(&self.world), source: source() }));
        }
        Err(ImportNotice::Refused {
            place: PlaceName::parse("/etc").expect("a place"),
            code: PLACE_OUTSIDE,
            kept: KeptLastGood::NothingBefore,
        })
    }
}

fn failed(flaw: Flaw, grants: Grants) -> Vec<String> {
    let report = run_feed(&mut bench(flaw, grants));
    report.failures().iter().map(|f| f.rule().to_string()).collect()
}

#[test]
fn a_careful_feed_passes_for_a_kind_that_grants_something_and_for_one_that_grants_nothing() {
    assert!(failed(Flaw::None, Grants::Something).is_empty());
    assert!(failed(Flaw::None, Grants::Nothing).is_empty());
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
        assert!(failed(flaw, Grants::Something).contains(&row.to_owned()), "{flaw:?}");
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
    assert!(matches!(Quiet(source()).watch(&Nobody), Err(CatalogError::Failed(_))));
    assert!(matches!(Quiet(source()).attach_to(&Plain), Err(ImportNotice::Widening { .. })));
}
