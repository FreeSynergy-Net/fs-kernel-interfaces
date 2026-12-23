//! The objects of this crate behind `Offers` run its rules, and the mapping runs the rules of the mapping.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use fs_kernel_catalogs::conformance::{run_offer_codec, run_offer_link, run_offers};
use fs_kernel_catalogs::registry::Keyed;
use fs_kernel_catalogs::software::{
    Artifact, ByLink, Cell, Compare, DestinationId, Mirror, MirrorState, NoCatalog, OFFER_KIND,
    Offer, OfferId, OfferRef, OfferRefusal, Offered, Offers, OrderKey, Provenance, REFUSED_UNKNOWN,
    Release, Released, Requirement, SignatureRef, TargetId, TrustName,
};
use fs_kernel_catalogs::{Fetched, Line, Seen, SourceId, SourceTrust, TrustRefusal, Vouched};
use fs_kernel_interfaces::module::{Applied, Page, PageQuery, Refusal};
use fs_kernel_interfaces::object::{
    CheckedName, Command, Dispatch, KindName, Node, Reply, TreeAsk,
};
use fs_kernel_os::PackageName;
use fs_kernel_signing::{Digest, SignatureKind};
use fs_kernel_types::{BasicValue, Text};

/// Enough for objects that never wait.
fn now<F: Future>(future: F) -> F::Output {
    let mut context = Context::from_waker(Waker::noop());
    match pin!(future).poll(&mut context) {
        Poll::Ready(answer) => answer,
        Poll::Pending => panic!("a test object waited"),
    }
}

fn name(text: &str) -> PackageName {
    PackageName::new(text).expect("a plain name")
}

fn artifact(signature: Option<SignatureRef>) -> Artifact {
    Artifact {
        cell: Cell {
            package: name("org.example.one"),
            version: Release::new("1.2.0").expect("a version"),
            target: TargetId::parse("linux-gnu+x86_64+rpm").expect("a target"),
        },
        digest: Digest::parse(&"a".repeat(64)).expect("hex"),
        size: 10,
        installed_size: Some(20),
        signature,
        mirrors: vec![Mirror {
            destination: DestinationId("github-release".into()),
            url: "https://example.org/one.rpm".into(),
            state: MirrorState::Live,
        }],
    }
}

fn detached(kind: &str, url: Option<&str>) -> SignatureRef {
    SignatureRef {
        kind: SignatureKind::new(kind).expect("a kind"),
        url: url.map(str::to_owned),
    }
}

fn sample_with(artifacts: Vec<Artifact>) -> Offered {
    let title = Line::plain(Text::parse("One").expect("a line"));
    let mut offer = Offer::new(name("org.example.one"), title);
    let mut release = Released::new(Release::new("1.2.0").expect("a version"));
    release.date = Some("2026-12-08".into());
    release.development = true;
    release.artifacts = artifacts;
    offer.releases = vec![release];
    offer.requires = vec![
        Requirement::of(
            name("org.example.two"),
            Compare::Ge,
            Release::new("2.0.0").expect("a version"),
        ),
        Requirement::any(name("org.example.three")),
    ];
    offer.properties.insert("fs:kind".into(), "module".into());
    let from = Provenance::new(
        SourceId("reference".into()),
        Seen {
            serial: 7,
            digest: Digest::parse(&"b".repeat(64)).expect("hex"),
        },
        ["openpgp-catalog", "tuf"]
            .map(|n| TrustName::new(n).expect("a name"))
            .to_vec(),
    );
    let order = OrderKey::new("appstream").expect("a name");
    Offered::new(offer, order, from)
}

fn sample() -> Offered {
    sample_with(vec![artifact(Some(detached(
        SignatureKind::OPENPGP_DETACHED,
        Some("https://example.org/one.rpm.asc"),
    )))])
}

/// A catalog behind a link that holds one offer.
struct Shelf(Offered);

impl Dispatch for Shelf {
    fn send(&self, _: Command) -> Reply<'_, Applied> {
        Box::pin(async { Err(Refusal::forbidden("read-only")) })
    }

    fn page<'a>(&'a self, _: &'a KindName, _: PageQuery) -> Reply<'a, Page> {
        Box::pin(async { Err(Refusal::from_wire("unsupported", 501, "page", None)) })
    }

    fn tree(&self, ask: TreeAsk) -> Reply<'_, Node> {
        let id = OfferId::new(&ask.root);
        let held =
            ask.kind.as_str() == OFFER_KIND && id.asked().is_some_and(|a| a.accepts(&self.0));
        let answer = held
            .then(|| self.0.to_node(&id))
            .ok_or_else(|| Refusal::from_wire(REFUSED_UNKNOWN, 404, "", None));
        Box::pin(async move { answer })
    }
}

#[test]
fn no_catalog_refuses_everything() {
    let asked = OfferRef::any_source(name("org.example.one"));
    let report = now(run_offers(&NoCatalog, &[], std::slice::from_ref(&asked)));
    assert!(report.failures().is_empty(), "{:?}", report.failures());
    assert_eq!(now(NoCatalog.offer(&asked)), Err(OfferRefusal::Unreachable));
}

#[test]
fn by_link_gives_what_is_held_and_refuses_the_rest() {
    let one = name("org.example.one");
    let held = [
        OfferRef::any_source(one.clone()),
        OfferRef::from_source(SourceId("reference".into()), one.clone()),
    ];
    let absent = [
        OfferRef::any_source(name("org.example.none")),
        OfferRef::from_source(SourceId("other".into()), one),
    ];
    let report = now(run_offers(&ByLink::new(Shelf(sample())), &held, &absent));
    assert!(report.failures().is_empty(), "{:?}", report.failures());
    assert_eq!(report.checked(), 6);
}

#[test]
fn the_mapping_keeps_its_rules() {
    let report = run_offer_codec(&sample());
    assert!(report.failures().is_empty(), "{:?}", report.failures());
}

#[test]
fn the_adapter_keeps_its_rules() {
    let report = now(run_offer_link(
        &sample(),
        name("org.example.none"),
        SourceId("other".into()),
    ));
    assert!(report.failures().is_empty(), "{:?}", report.failures());
    assert_eq!(report.checked(), 10);
}

/// No signature, the signature kind `none` and an embedded one stay three different things.
#[test]
fn unsigned_and_none_are_not_the_same() {
    let id = OfferId::new("org.example.one");
    let kinds = [None, Some(detached(SignatureKind::NONE, None))];
    let offered = sample_with(kinds.into_iter().map(artifact).collect());
    assert_eq!(Offered::from_node(&offered.to_node(&id)), Ok(offered));
}

#[test]
fn only_offered_mirrors_travel() {
    let mut file = artifact(None);
    file.mirrors[0].state = MirrorState::Pending;
    let id = OfferId::new("org.example.one");
    let read = Offered::from_node(&sample_with(vec![file]).to_node(&id)).expect("an offer");
    assert_eq!(read.offer().releases[0].artifacts[0].mirrors.len(), 0);
}

#[test]
fn an_identity_that_is_none_is_no_question() {
    for wire in ["", "/reference", "org.example.one/", " org.example.one"] {
        assert_eq!(OfferId::new(wire).asked(), None, "{wire:?}");
    }
}

/// Who vouched is the name of the trust object, taken from its proof.
#[test]
fn the_trust_name_is_the_one_that_vouched() {
    struct Tuf;
    impl Keyed for Tuf {
        fn key(&self) -> &'static str {
            "tuf"
        }
    }
    impl SourceTrust for Tuf {
        fn check(&self, _: &Fetched<'_>) -> Result<Vouched, TrustRefusal> {
            Err(TrustRefusal::NoRoot)
        }
    }
    let proof = Vouched::by(&Tuf, 1, Digest::parse(&"c".repeat(64)).expect("hex"));
    assert_eq!(TrustName::of(&proof), TrustName::new("tuf"));
    assert_eq!(TrustName::new("two names"), None);
}
