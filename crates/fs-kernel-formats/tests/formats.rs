//! The leaf of the formats contract: the checked words, the declaration, what counts in a finding.

use fs_kernel_formats::conformance::{Known, run_sniffer};
use fs_kernel_formats::registry::Keyed;
use fs_kernel_formats::{
    Address, Candidate, Declared, Ending, Evidence, Finding, FormatSpec, HEAD_LIMIT, HostPattern,
    KindKey, MediaType, Openness, Sample, ServiceSpec, Sniffer, SpecFault,
};

fn media(text: &str) -> MediaType {
    MediaType::new(text).expect("a media type")
}

/// Knows PDF by its first bytes and claims nothing else.
struct Magic;

impl Keyed for Magic {
    fn key(&self) -> &'static str {
        "test-magic"
    }
}

impl Sniffer for Magic {
    fn sniff(&self, sample: &Sample<'_>) -> Vec<Candidate> {
        if sample.head().starts_with(b"%PDF-") {
            return vec![Candidate::new(
                media("application/pdf"),
                Evidence::Content,
                self.key(),
            )];
        }
        if sample.head().starts_with(b"MZ") {
            return vec![Candidate::new(
                media("application/vnd.microsoft.portable-executable"),
                Evidence::Content,
                self.key(),
            )];
        }
        Vec::new()
    }
}

/// Believes the claim and the ending.
struct Hearsay;

impl Keyed for Hearsay {
    fn key(&self) -> &'static str {
        "test-hearsay"
    }
}

impl Sniffer for Hearsay {
    fn sniff(&self, sample: &Sample<'_>) -> Vec<Candidate> {
        let mut found: Vec<Candidate> = sample
            .claim()
            .map(|c| Candidate::new(c.clone(), Evidence::Claim, self.key()))
            .into_iter()
            .collect();
        if sample
            .name()
            .is_some_and(|n| Ending::of_name(n).iter().any(|e| e.as_str() == "pdf"))
        {
            found.push(Candidate::new(
                media("application/pdf"),
                Evidence::Name,
                self.key(),
            ));
        }
        found
    }
}

/// Breaks the rule: turns a mere claim into content evidence.
struct Gullible;

impl Keyed for Gullible {
    fn key(&self) -> &'static str {
        "test-gullible"
    }
}

impl Sniffer for Gullible {
    fn sniff(&self, sample: &Sample<'_>) -> Vec<Candidate> {
        sample
            .claim()
            .map(|c| Candidate::new(c.clone(), Evidence::Content, self.key()))
            .into_iter()
            .collect()
    }
}

#[test]
fn a_media_type_is_folded_checked_and_loses_its_parameters() {
    assert_eq!(
        media("Text/Markdown; charset=utf-8").as_str(),
        "text/markdown"
    );
    assert_eq!(
        media("application/vnd.oasis.opendocument.text").kind(),
        "application"
    );
    assert_eq!(media("application/ld+json").subtype(), "ld+json");
    for bad in [
        "",
        "text",
        "text/",
        "/plain",
        "te xt/plain",
        "text/pl ain",
        "text/plain/x",
        "-a/b",
        "a/*",
    ] {
        assert_eq!(MediaType::new(bad), None, "{bad:?}");
    }
    assert_eq!(MediaType::new(&format!("a/{}", "b".repeat(128))), None);
    assert_eq!(
        MediaType::of_scheme("webcal").unwrap().as_str(),
        "x-scheme-handler/webcal"
    );
    assert_eq!(MediaType::of_scheme("web cal"), None);
}

#[test]
fn endings_are_read_from_a_name_the_longest_first() {
    let of = |name: &str| -> Vec<String> {
        Ending::of_name(name)
            .iter()
            .map(|e| e.as_str().to_owned())
            .collect()
    };
    assert_eq!(of("Report.TAR.GZ"), ["tar.gz", "gz"]);
    assert_eq!(of("/home/a.b/notes.md"), ["md"]);
    assert_eq!(of(r"C:\dir.x\notes.md"), ["md"]);
    assert_eq!(of("README"), Vec::<String>::new());
    assert_eq!(of(".profile"), Vec::<String>::new());
    assert_eq!(of("odd."), Vec::<String>::new());
    assert_eq!(Ending::new(".MD").unwrap().as_str(), "md");
    for bad in ["", ".", "a b", "a/b", "..md", "md.", &"x".repeat(33)] {
        assert_eq!(Ending::new(bad), None, "{bad:?}");
    }
}

#[test]
fn an_unclear_word_is_closed_and_a_declaration_names_its_own_faults() {
    assert_eq!(
        Openness::from_word("open-specification"),
        Openness::Specification
    );
    assert_eq!(Openness::from_word("open-reference"), Openness::Reference);
    for unclear in ["", "open", "OPEN-SPECIFICATION", "mostly-open"] {
        assert!(!Openness::from_word(unclear).is_open(), "{unclear:?}");
    }
    assert_eq!(
        Openness::from_word(Openness::Reference.as_str()),
        Openness::Reference
    );

    let mut spec = FormatSpec::new(media("text/markdown"));
    assert!(
        !spec.open.is_open(),
        "a new declaration is closed until it says otherwise"
    );
    assert_eq!(spec.faults(), [SpecFault::NoDirection, SpecFault::NoShape]);
    spec.reads = true;
    spec.shapes.push(KindKey::new("note.document").unwrap());
    spec.open = Openness::Specification;
    assert_eq!(spec.faults(), [SpecFault::OpenWithoutReason]);
    spec.open_reason
        .push_str("CommonMark is a free, complete specification");
    assert_eq!(spec.faults(), []);
    assert_eq!(
        ServiceSpec::new().faults(),
        [SpecFault::NoDirection, SpecFault::NoShape]
    );
    assert_eq!(SpecFault::NoShape.code(), "format-spec-no-shape");
    for bad in ["", "Note", "1note", "note document", &"n".repeat(65)] {
        assert_eq!(KindKey::new(bad), None, "{bad:?}");
    }
}

#[test]
fn the_bytes_beat_the_name_and_the_name_beats_the_claim() {
    let claim = media("application/pdf");
    let program = Sample::new(b"MZ\x90\x00")
        .named("invoice.pdf")
        .claimed(&claim);
    let finding = Finding::sniffed(&program, [&Hearsay as &dyn Sniffer, &Magic]);
    let counting: Vec<&str> = finding.counting().map(|c| c.media_type.as_str()).collect();
    assert_eq!(counting, ["application/vnd.microsoft.portable-executable"]);
    assert!(
        finding.disagrees(),
        "the person is told that claim and name say something else"
    );

    let mut pdf = FormatSpec::new(claim.clone());
    pdf.reads = true;
    assert!(
        !pdf.answers(&finding),
        "a program that claims to be a PDF is not opened as a PDF"
    );

    let honest = Sample::new(b"%PDF-1.7")
        .named("invoice.pdf")
        .claimed(&claim);
    let finding = Finding::sniffed(&honest, [&Magic as &dyn Sniffer, &Hearsay]);
    assert!(pdf.answers(&finding) && !finding.disagrees());

    // No bytes known: the name counts, the claim alone would too.
    let unknown = Sample::new(b"plain words").named("invoice.pdf");
    let finding = Finding::sniffed(&unknown, [&Magic as &dyn Sniffer, &Hearsay]);
    assert!(pdf.answers(&finding));
    assert!(
        !pdf.answers(&Finding::new()),
        "nothing found, nothing answered"
    );
}

#[test]
fn a_sample_never_holds_more_than_the_head() {
    let long = vec![7_u8; HEAD_LIMIT + 100];
    assert_eq!(Sample::new(&long).head().len(), HEAD_LIMIT);
    assert_eq!(Sample::new(b"ab").head(), b"ab");
}

#[test]
fn a_host_pattern_is_compared_by_labels() {
    let below = HostPattern::new("*.Example.org").unwrap();
    assert!(below.matches("api.example.org") && below.matches("a.b.example.org."));
    for other in ["example.org", "evilexample.org", "example.org.evil.net", ""] {
        assert!(!below.matches(other), "{other:?}");
    }
    let exact = HostPattern::new("api.example.org").unwrap();
    assert!(exact.matches("API.example.org") && !exact.matches("x.api.example.org"));
    for bad in [
        "",
        "*",
        "*.org",
        "a.*.org",
        "*a.example.org",
        "a..b",
        "-a.org",
        "a_b.org",
        "a.org/x",
    ] {
        assert_eq!(HostPattern::new(bad), None, "{bad:?}");
    }

    let mut service = ServiceSpec::new();
    service.hosts.push(below);
    let mut finding = Finding::new();
    assert!(!service.answers(&finding), "no host, no answer");
    finding.host = Some("api.example.org".to_owned());
    assert!(service.answers(&finding));
    assert!(
        !ServiceSpec::new().answers(&finding),
        "a self-hosted service declares no host"
    );
}

#[test]
fn an_address_is_taken_from_a_parser_and_only_its_scheme_is_checked() {
    let address = Address::new("HTTPS", Some("Example.org."), "https://example.org/a").unwrap();
    assert_eq!(
        (address.scheme.as_str(), address.host.as_deref()),
        ("https", Some("example.org"))
    );
    for bad in ["", "1http", "ht tp", "http:"] {
        assert_eq!(Address::new(bad, None, "x"), None, "{bad:?}");
    }
}

#[test]
fn the_rules_pass_an_honest_sniffer_and_turn_red_on_one_that_believes_a_claim() {
    let pdf = [Known {
        head: b"%PDF-1.7\n",
        media_type: media("application/pdf"),
    }];
    let report = run_sniffer(&Magic, &pdf);
    assert_eq!(report.failures, Vec::<String>::new());
    assert_eq!(report.checked, 2 + 4);
    assert_eq!(run_sniffer(&Hearsay, &[]).failures, Vec::<String>::new());
    let red = run_sniffer(&Gullible, &[]);
    assert_eq!(
        red.failures,
        ["a claim and a name without bytes never become content evidence"]
    );
    let blind = run_sniffer(&Hearsay, &pdf);
    assert!(
        blind
            .failures
            .iter()
            .any(|f| f.contains("recognised from its bytes")),
        "{:#?}",
        blind.failures
    );
}
