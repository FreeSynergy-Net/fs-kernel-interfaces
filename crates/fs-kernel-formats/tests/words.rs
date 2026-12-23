//! The checked words of a declaration: media type, ending, kind, openness, host pattern, address, sample.

mod common;

use common::media;
use fs_kernel_formats::CheckedName;
use fs_kernel_formats::{
    Address, Declared, Ending, Finding, FormatSpec, HEAD_LIMIT, HostPattern, KindKey, Openness,
    Sample, ServiceSpec, SpecFault,
};
use fs_kernel_types::MediaType;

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
    spec.shapes.push(KindKey::parse("note.document").unwrap());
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
        assert!(KindKey::parse(bad).is_err(), "{bad:?}");
    }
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
        (address.scheme(), address.host()),
        ("https", Some("example.org"))
    );
    assert_eq!(address.whole(), "https://example.org/a");
    for bad in ["", "1http", "ht tp", "http:"] {
        assert_eq!(Address::new(bad, None, "x"), None, "{bad:?}");
    }
}
