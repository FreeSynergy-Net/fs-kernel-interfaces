//! What counts in a finding (the bytes beat the name, the name beats the claim; sub-class-of) and the sniffer rules.

mod common;

use common::{Eager, Gullible, Hearsay, Magic, System, media};
use fs_kernel_formats::conformance::{General, Known, run_sniffer};
use fs_kernel_formats::{Declared, Finding, FormatSpec, Sample, Sniffer};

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
        finding.disagrees([]),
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
    assert!(pdf.answers(&finding) && !finding.disagrees([]));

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
fn the_rules_pass_an_honest_sniffer_and_turn_red_on_one_that_believes_a_claim() {
    let pdf = [Known {
        head: b"%PDF-1.7\n",
        media_type: media("application/pdf"),
    }];
    let report = run_sniffer(&Magic, &pdf, &[]);
    assert!(report.failures().is_empty(), "{:?}", report.failures());
    assert_eq!(report.checked(), 2 + 4);
    let report = run_sniffer(&Hearsay, &[], &[]);
    assert!(report.failures().is_empty(), "{:?}", report.failures());
    let red = run_sniffer(&Gullible, &[], &[]);
    assert_eq!(
        red.failures(),
        ["a claim and a name without bytes never become content evidence"]
    );
    let blind = run_sniffer(&Hearsay, &pdf, &[]);
    assert!(
        blind
            .failures()
            .iter()
            .any(|f| f.contains("recognised from its bytes")),
        "{:#?}",
        blind.failures()
    );
}

fn reading(media_type: &str, general: &[&str]) -> FormatSpec {
    let mut spec = FormatSpec::new(media(media_type));
    spec.reads = true;
    spec.sub_class_of = general.iter().map(|g| media(g)).collect();
    spec
}

fn found(head: &[u8], name: &str) -> Finding {
    Finding::sniffed(&Sample::new(head).named(name), [&System as &dyn Sniffer])
}

#[test]
fn a_format_without_magic_is_answered_when_the_bytes_prove_its_general_type() {
    let markdown = reading("text/markdown", &["text/plain"]);
    let odf = reading(
        "application/vnd.oasis.opendocument.text",
        &["application/zip"],
    );
    let pdf = reading("application/pdf", &[]);
    let known = [&markdown, &odf, &pdf];

    let notes = found(b"# Notes\n\nplain words", "notes.md");
    assert!(
        markdown.answers(&notes),
        "a .md file whose bytes are text/plain is Markdown"
    );
    assert!(!notes.disagrees(known), "and that is no disagreement");
    assert!(!odf.answers(&notes) && !pdf.answers(&notes));

    let letter = found(b"PK\x03\x04 rest of an archive", "letter.odt");
    assert!(odf.answers(&letter) && !letter.disagrees(known));
    assert!(!markdown.answers(&letter));

    // Without the declaration the same finding IS a disagreement: nothing says Markdown is a kind of plain text.
    assert!(notes.disagrees([]));
}

#[test]
fn a_name_never_counts_against_bytes_that_prove_something_else() {
    let markdown = reading("text/markdown", &["text/plain"]);
    let pdf = reading("application/pdf", &[]);
    let known = [&markdown, &pdf];
    for (name, spec) in [("invoice.pdf", &pdf), ("notes.md", &markdown)] {
        let program = found(b"MZ\x90\x00\x03", name);
        assert!(
            !spec.answers(&program),
            "{name}: a program is answered by nobody here"
        );
        assert!(program.disagrees(known), "{name}: and the person is told");
    }
    // A sub-class word in the declaration does not help when no candidate names the format at all.
    assert!(!markdown.answers(&found(b"plain words", "notes.txt")));
}

#[test]
fn a_sniffer_that_names_a_more_special_type_than_the_bytes_prove_turns_the_rules_red() {
    let general = [General {
        head: b"# plain words",
        name: "notes.md",
        at_most: vec![media("text/plain")],
    }];
    let report = run_sniffer(&System, &[], &general);
    assert!(report.failures().is_empty(), "{:?}", report.failures());
    let red = run_sniffer(&Eager, &[], &general);
    assert_eq!(
        red.failures(),
        ["notes.md: a content answer names no more special type than the bytes prove"]
    );
}
