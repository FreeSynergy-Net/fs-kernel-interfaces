//! `open::answer`, the two rules of the review of F-1c: a lying name is told also when something opens, and the same
//! package in two sources takes the worse word about sealing, whatever the order of the sources.

use fs_kernel_catalogs::Line;
use fs_kernel_catalogs::open::{Answer, Asked, Here, Sources, Want, answer};
use fs_kernel_catalogs::software::{Offer, Requirement};
use fs_kernel_formats::CheckedName;
use fs_kernel_formats::{Candidate, Evidence, Finding, FormatSpec, KindKey, Openness};
use fs_kernel_os::PackageName;
use fs_kernel_types::MediaType;

const MD: &str = "text/markdown";

fn media(text: &str) -> MediaType {
    MediaType::new(text).unwrap()
}

fn format(media_type: &str, reads: bool, writes: bool, open: Openness) -> FormatSpec {
    let mut spec = FormatSpec::new(media(media_type));
    spec.reads = reads;
    spec.writes = writes;
    spec.open = open;
    spec.shapes = vec![KindKey::parse("note.document").unwrap()];
    spec
}

fn offer(name: &str, formats: Vec<FormatSpec>) -> Offer {
    let mut offer = Offer::new(PackageName::new(name).unwrap(), Line::default());
    offer.formats = formats;
    offer
}

fn found(media_type: &str, evidence: Evidence) -> Finding {
    let mut finding = Finding::new();
    finding
        .candidates
        .push(Candidate::new(media(media_type), evidence, "test"));
    finding
}

fn none() -> Sources<'static> {
    Sources {
        offers: &[],
        unasked: 0,
    }
}

/// A machine where everything fits; it can seal exactly the offers that require the sandbox package.
struct Machine;

impl Here for Machine {
    fn fits(&self, _offer: &Offer) -> bool {
        true
    }

    fn sealed(&self, offer: &Offer) -> bool {
        !offer.requires.is_empty()
    }

    fn writes_closed(&self, _format: &FormatSpec) -> bool {
        false
    }
}

#[test]
fn a_lying_name_that_opens_as_what_the_bytes_are_is_told() {
    let csv = offer(
        "net.fs.format.csv",
        vec![format("text/csv", true, false, Openness::Specification)],
    );
    let mut finding = found("application/pdf", Evidence::Name);
    finding
        .candidates
        .push(Candidate::new(media("text/csv"), Evidence::Content, "test"));
    let asked = Asked::new(finding, Want::Read);
    let Answer::Opens { with, known } =
        answer(&asked, std::slice::from_ref(&csv), none(), &Machine)
    else {
        panic!("the package for what the bytes are is installed");
    };
    assert_eq!(with[0].package.as_str(), "net.fs.format.csv");
    assert!(
        known.disagrees,
        "it opens as CSV although it is called PDF: said"
    );
    // an honest name: nothing to tell
    let honest = Asked::new(found("text/csv", Evidence::Content), Want::Read);
    let Answer::Opens { known, .. } = answer(&honest, &[csv], none(), &Machine) else {
        panic!("opens");
    };
    assert!(!known.disagrees);
}

#[test]
fn the_same_package_in_two_sources_takes_the_worse_word_about_sealing_in_both_orders() {
    let plain = offer(
        "net.fs.format.markdown",
        vec![format(MD, true, false, Openness::Specification)],
    );
    let mut sealed = plain.clone();
    sealed.requires = vec![Requirement::any(
        PackageName::new("net.fs.sandbox").unwrap(),
    )];
    let asked = Asked::new(found(MD, Evidence::Content), Want::Read);
    for offers in [[plain.clone(), sealed.clone()], [sealed, plain]] {
        let sources = Sources {
            offers: &offers,
            unasked: 0,
        };
        let Answer::Loadable { packages, .. } = answer(&asked, &[], sources, &Machine) else {
            panic!("loadable");
        };
        assert_eq!(packages.len(), 1);
        assert!(
            packages[0].runs_unsealed,
            "one unsealed offer = said unsealed"
        );
    }
}
