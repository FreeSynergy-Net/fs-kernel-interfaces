//! The many-valued facts of an offer (`Entry::holds`) and the rule of the raw view (`RawKind::of`).

use fs_kernel_catalogs::open::{FACT_READS, FACT_WRITES, RawKind};
use fs_kernel_catalogs::software::Offer;
use fs_kernel_catalogs::{Entry, Line};
use fs_kernel_formats::CheckedName;
use fs_kernel_formats::{FormatSpec, KindKey, Openness};
use fs_kernel_os::PackageName;
use fs_kernel_types::MediaType;

const MD: &str = "text/markdown";
const DOCX: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";

fn format(media_type: &str, reads: bool, writes: bool, open: Openness) -> FormatSpec {
    let mut spec = FormatSpec::new(MediaType::new(media_type).unwrap());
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

#[test]
fn the_facts_of_an_offer_hold_for_every_media_type_it_handles() {
    let both = offer(
        "net.fs.format.office",
        vec![
            format(MD, true, false, Openness::Specification),
            format(DOCX, true, true, Openness::Closed),
        ],
    );
    assert!(both.holds(FACT_READS, MD) && both.holds(FACT_READS, DOCX));
    assert!(both.holds(FACT_WRITES, DOCX) && !both.holds(FACT_WRITES, MD));
    assert!(!both.holds(FACT_READS, "text/csv"));
    // every other fact is the single-valued property
    assert!(!both.holds("homepage", "https://example.org"));
}

#[test]
fn raw_is_text_only_for_valid_text() {
    assert_eq!(RawKind::of(b"<html><script>x()</script>"), RawKind::Text);
    assert_eq!(RawKind::of(&[0xFF, 0xFE, b'a', 0]), RawKind::Text);
    assert_eq!(RawKind::of(b"\x7fELF\x02\x01\x01\x00"), RawKind::Bytes);
    assert_eq!(RawKind::of(&[b'a', 0xC3, 0x28, b'b']), RawKind::Bytes);
    // a character cut off by OUR bound is still text
    assert_eq!(RawKind::of(&"gr\u{fc}n".as_bytes()[..3]), RawKind::Text);
    assert_eq!(RawKind::of(b""), RawKind::Text);
}
