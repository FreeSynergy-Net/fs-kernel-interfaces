//! `open::answer`: the three honest answers and the order of the reasons, on small offers.
//!
//! Pattern: Table-driven tests over one fixture (a Markdown reader, an ODF writer, a closed writer, a service).

use fs_kernel_catalogs::Line;
use fs_kernel_catalogs::open::{Answer, Asked, Here, RawKind, Reason, Sources, Want, answer};
use fs_kernel_catalogs::software::Offer;
use fs_kernel_formats::CheckedName;
use fs_kernel_formats::{
    Candidate, Evidence, Finding, FormatSpec, HostPattern, KindKey, Openness, ServiceSpec,
};
use fs_kernel_os::PackageName;
use fs_kernel_types::MediaType;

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

/// This machine: which packages fit, which are sealed, whether closed formats are written.
struct Machine {
    unfit: &'static [&'static str],
    sealed: &'static [&'static str],
    writes_closed: bool,
}

const PLAIN: Machine = Machine {
    unfit: &[],
    sealed: &[],
    writes_closed: false,
};

impl Here for Machine {
    fn fits(&self, offer: &Offer) -> bool {
        !self.unfit.contains(&offer.name.as_str())
    }

    fn sealed(&self, offer: &Offer) -> bool {
        self.sealed.contains(&offer.name.as_str())
    }

    fn writes_closed(&self, _format: &FormatSpec) -> bool {
        self.writes_closed
    }
}

const MD: &str = "text/markdown";
const DOCX: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";

fn none() -> Sources<'static> {
    Sources {
        offers: &[],
        unasked: 0,
    }
}

fn reason(answer: &Answer) -> &str {
    match answer {
        Answer::Nobody { reason, .. } => reason.key(),
        other => panic!("not Nobody: {other:?}"),
    }
}

#[test]
fn installed_opens_and_says_when_it_runs_unsealed() {
    let installed = [
        offer(
            "net.fs.format.markdown",
            vec![format(MD, true, true, Openness::Specification)],
        ),
        offer(
            "net.fs.format.md2",
            vec![format(MD, true, false, Openness::Specification)],
        ),
    ];
    let here = Machine {
        sealed: &["net.fs.format.md2"],
        ..PLAIN
    };
    let asked = Asked::new(found(MD, Evidence::Content), Want::Read);
    let Answer::Opens { with, .. } = answer(&asked, &installed, none(), &here) else {
        panic!("installed must open");
    };
    let got: Vec<(&str, bool)> = with
        .iter()
        .map(|o| (o.package.as_str(), o.runs_unsealed))
        .collect();
    assert_eq!(
        got,
        [
            ("net.fs.format.markdown", true),
            ("net.fs.format.md2", false)
        ]
    );
    // only the one that writes is an opener for writing
    let asked = Asked::new(found(MD, Evidence::Content), Want::Write);
    let Answer::Opens { with, .. } = answer(&asked, &installed, none(), &here) else {
        panic!("one writes");
    };
    assert_eq!(with.len(), 1);
    assert_eq!(with[0].package.as_str(), "net.fs.format.markdown");
}

#[test]
fn installed_wins_over_the_catalog_and_loadable_names_only_what_matches_and_fits() {
    let md = offer(
        "net.fs.format.markdown",
        vec![format(MD, true, false, Openness::Specification)],
    );
    let other = offer(
        "net.fs.format.csv",
        vec![format("text/csv", true, false, Openness::Specification)],
    );
    let arm = offer(
        "net.fs.format.md-arm",
        vec![format(MD, true, false, Openness::Specification)],
    );
    let catalog = [md.clone(), other, arm, md.clone()];
    let here = Machine {
        unfit: &["net.fs.format.md-arm"],
        ..PLAIN
    };
    let asked = Asked::new(found(MD, Evidence::Content), Want::Read);
    let sources = Sources {
        offers: &catalog,
        unasked: 1,
    };
    // a source that could not be asked does not matter when something was found
    let Answer::Loadable { packages, known } = answer(&asked, &[], sources, &here) else {
        panic!("one step away");
    };
    let names: Vec<&str> = packages.iter().map(|l| l.package.as_str()).collect();
    assert_eq!(names, ["net.fs.format.markdown"], "matching, fitting, once");
    assert!(
        packages[0].runs_unsealed,
        "not proven sealed = said unsealed"
    );
    assert!(!known.disagrees && known.raw.is_none());
    assert_eq!(known.with_raw(RawKind::Text).raw, Some(RawKind::Text));
    // installed: the catalog is not even named
    let opens = answer(&asked, &[md], sources, &here);
    assert!(matches!(opens, Answer::Opens { .. }));
}

#[test]
fn nobody_gives_the_first_reason_that_holds() {
    let md_reader = offer(
        "net.fs.format.markdown",
        vec![format(MD, true, false, Openness::Specification)],
    );
    let docx_writer = offer(
        "net.fs.format.docx",
        vec![format(DOCX, true, true, Openness::Closed)],
    );
    let catalog = [md_reader, docx_writer];
    let all = Sources {
        offers: &catalog,
        unasked: 0,
    };
    let one_missing = Sources {
        offers: &catalog,
        unasked: 1,
    };
    let unfit = Machine {
        unfit: &["net.fs.format.markdown", "net.fs.format.docx"],
        ..PLAIN
    };
    let read = |m: &str| Asked::new(found(m, Evidence::Content), Want::Read);
    let write = |m: &str| Asked::new(found(m, Evidence::Content), Want::Write);

    let unknown = Asked::new(Finding::new(), Want::Read);
    assert_eq!(
        reason(&answer(&unknown, &[], one_missing, &PLAIN)),
        Reason::UNKNOWN_TYPE
    );
    // "could not ask" comes before every "nobody has it"
    assert_eq!(
        reason(&answer(&read("image/x-xcf"), &[], one_missing, &PLAIN)),
        Reason::COULD_NOT_ASK
    );
    assert_eq!(
        reason(&answer(&read(MD), &[], one_missing, &unfit)),
        Reason::COULD_NOT_ASK
    );
    assert_eq!(
        reason(&answer(&read(MD), &[], all, &unfit)),
        Reason::NOT_FOR_THIS_MACHINE
    );
    assert_eq!(
        reason(&answer(&write(DOCX), &[], all, &PLAIN)),
        Reason::CLOSED_WRITE
    );
    assert_eq!(
        reason(&answer(&write(MD), &[], all, &PLAIN)),
        Reason::NO_PACKAGE
    );
    assert_eq!(
        reason(&answer(&read("image/x-xcf"), &[], all, &PLAIN)),
        Reason::NO_PACKAGE
    );
    // the same closed writer, installed: still nobody for writing, and it opens for reading
    let installed = [catalog[1].clone()];
    assert_eq!(
        reason(&answer(&write(DOCX), &installed, none(), &PLAIN)),
        Reason::CLOSED_WRITE
    );
    assert!(matches!(
        answer(&read(DOCX), &installed, none(), &PLAIN),
        Answer::Opens { .. }
    ));
    // the person's policy lets it write
    let lax = Machine {
        writes_closed: true,
        ..PLAIN
    };
    assert!(matches!(
        answer(&write(DOCX), &installed, none(), &lax),
        Answer::Opens { .. }
    ));
}

#[test]
fn a_name_the_bytes_contradict_opens_nothing_and_is_told() {
    let pdf = offer(
        "net.fs.format.pdf",
        vec![format(
            "application/pdf",
            true,
            false,
            Openness::Specification,
        )],
    );
    let mut finding = found("application/pdf", Evidence::Name);
    finding.candidates.push(Candidate::new(
        media("application/x-executable"),
        Evidence::Content,
        "test",
    ));
    let asked = Asked::new(finding, Want::Read);
    let got = answer(&asked, &[pdf], none(), &PLAIN);
    let Answer::Nobody { reason, known } = got else {
        panic!("a program called invoice.pdf is not opened as a PDF");
    };
    assert_eq!(reason.key(), Reason::NO_PACKAGE);
    assert!(known.disagrees);
}

#[test]
fn a_service_answers_by_host_in_the_wanted_direction() {
    let mut service = ServiceSpec::new();
    service.hosts = vec![HostPattern::new("*.example.org").unwrap()];
    service.reads = true;
    service.shapes = vec![KindKey::parse("event").unwrap()];
    let mut connection = offer("net.fs.connection.example", Vec::new());
    connection.services = vec![service];
    let mut finding = Finding::new();
    finding.host = Some("cal.example.org".to_owned());
    let installed = [connection];
    let read = Asked::new(finding.clone(), Want::Read);
    assert!(matches!(
        answer(&read, &installed, none(), &PLAIN),
        Answer::Opens { .. }
    ));
    let write = Asked::new(finding, Want::Write);
    assert_eq!(
        reason(&answer(&write, &installed, none(), &PLAIN)),
        Reason::NO_PACKAGE
    );
}
