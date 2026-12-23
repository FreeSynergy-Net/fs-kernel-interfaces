//! A module that waits for its owner (`me` is not made yet): the kind `not-set-up-yet` 503, the notice of an empty page and the
//! wire field `RecordPage.notice @6` (appended, 0.6.17).
//! Pattern: Specification - one test per rule; the table of `OwnerProblem::refusal` is the ONE decision that only `NoMe` is
//! "not set up yet" and every other problem fails closed.

use capnp::traits::HasStructSize;
use fs_kernel_decision::ReasonCode;
use fs_kernel_interfaces::formsource_capnp::{notice, record_page};
use fs_kernel_interfaces::module::{Notice, Page, kinds};
use fs_kernel_interfaces::object::Keyed;
use fs_kernel_interfaces::owner::OwnerProblem;
use fs_kernel_types::ObjectName;
use fs_kernel_types::contract_name::CheckedName;

fn no_me() -> OwnerProblem {
    OwnerProblem::NoMe {
        hint: "create me first".into(),
    }
}

fn unreachable_() -> OwnerProblem {
    OwnerProblem::Unreachable {
        reason: "person does not answer".into(),
    }
}

fn invalid() -> OwnerProblem {
    OwnerProblem::Invalid {
        reason: "not a uuid".into(),
    }
}

#[test]
fn the_kind_is_registered_with_503() {
    let all = kinds::registry();
    let kind = all.get("not-set-up-yet").expect("registered");
    assert_eq!(kind.status().code(), 503);
}

#[test]
fn no_me_refuses_not_set_up_yet_and_notices() {
    let r = no_me().refusal();
    assert_eq!(r.kind().key(), "not-set-up-yet");
    assert_eq!(r.status().code(), 503);
    assert_eq!(r.detail(), "owner-no-me");
    assert_eq!(no_me().notice(), Some(Notice::not_set_up_yet()));
}

/// The table: the problem, the kind it is answered with (always 503) and whether an empty page with a notice is allowed.
#[test]
fn other_problems_fail_closed() {
    let table = [
        (no_me(), "not-set-up-yet", "owner-no-me", true),
        (unreachable_(), "unavailable", "owner-unreachable", false),
        (invalid(), "unavailable", "owner-invalid", false),
    ];
    for (problem, kind, detail, noticed) in table {
        let r = problem.refusal();
        assert_eq!(r.kind().key(), kind, "{problem}");
        assert_eq!(r.status().code(), 503, "{problem}");
        assert_eq!(r.detail(), detail, "{problem}");
        assert_eq!(problem.notice().is_some(), noticed, "{problem}");
    }
}

#[test]
fn the_notice_names_the_common_text() {
    let n = Notice::not_set_up_yet();
    assert_eq!(n.kind().as_str(), "not-set-up-yet");
    assert_eq!(n.text().as_str(), "common.not-set-up-yet");
    assert!(n.says(kinds::NOT_SET_UP_YET));
    assert!(!n.says(kinds::FORBIDDEN));
}

#[test]
fn a_notice_round_trips_and_a_bad_one_is_none() {
    let n = Notice::not_set_up_yet();
    assert_eq!(
        Notice::from_wire(n.kind().as_str(), n.text().as_str()),
        Some(n)
    );
    assert_eq!(Notice::from_wire("", "common.x"), None);
    assert_eq!(Notice::from_wire("Not-Set-Up", "common.x"), None);
    assert_eq!(Notice::from_wire("not-set-up-yet", ""), None);
    assert_eq!(Notice::from_wire("not-set-up-yet", "Common.Upper"), None);
}

#[test]
fn a_notice_carries_the_text_it_was_given() {
    let text = ObjectName::parse("common.other-text").unwrap();
    let n = Notice::new(kinds::UNAVAILABLE, text.clone());
    assert!(n.says(kinds::UNAVAILABLE));
    assert_eq!(n.text(), &text);
    assert_eq!(n.kind(), &ReasonCode::parse("unavailable").unwrap());
}

#[test]
fn noticed_page_is_empty_and_last() {
    let p = Page::noticed(Notice::not_set_up_yet());
    assert_eq!(p.records, vec![]);
    assert_eq!(p.next, "");
    assert_eq!((p.total, p.estimate), (None, None));
    assert_eq!(p.notice, Some(Notice::not_set_up_yet()));
    assert_eq!(Page::default().notice, None, "an ordinary page has none");
}

fn read(bytes: &[u8]) -> capnp::message::Reader<capnp::serialize::OwnedSegments> {
    capnp::serialize::read_message(&mut &bytes[..], capnp::message::ReaderOptions::new()).unwrap()
}

/// A `RecordPage` in the shape BEFORE `notice` (3 data words, 2 pointers, all null) with `total` 7 and `hasTotal` set.
fn old_bytes() -> Vec<u8> {
    let mut bytes = vec![0, 0, 0, 0, 6, 0, 0, 0]; // one segment of 6 words
    bytes.extend([0, 0, 0, 0, 3, 0, 2, 0]); // root: struct, data 3, pointers 2
    bytes.extend([7, 0, 0, 0, 0, 0, 0, 0]); // total
    bytes.extend([1, 0, 0, 0, 0, 0, 0, 0]); // hasTotal
    bytes.extend([0; 8]); // totalEstimated, hasEstimate
    bytes.extend([0; 2 * 8]); // records, may
    bytes
}

#[test]
fn old_page_bytes_read_with_no_notice() {
    let msg = read(&old_bytes());
    let page = msg.get_root::<record_page::Reader<'_>>().unwrap();
    assert_eq!(page.get_total(), 7);
    assert!(page.get_has_total());
    assert!(
        !page.has_notice(),
        "the new reader sees no notice on an old page"
    );
}

fn write(with: Option<&Notice>) -> Vec<u8> {
    let mut msg = capnp::message::Builder::new_default();
    {
        let mut page = msg.init_root::<record_page::Builder<'_>>();
        page.set_total(7);
        page.set_has_total(true);
        if let Some(n) = with {
            let mut out = page.init_notice();
            out.set_kind(n.kind().as_str());
            out.set_text(n.text().as_str());
        }
    }
    capnp::serialize::write_message_to_words(&msg)
}

fn notice_of(bytes: &[u8]) -> Option<Notice> {
    let msg = read(bytes);
    let page = msg.get_root::<record_page::Reader<'_>>().unwrap();
    if !page.has_notice() {
        return None;
    }
    let n: notice::Reader<'_> = page.get_notice().unwrap();
    Notice::from_wire(
        n.get_kind().unwrap().to_str().unwrap(),
        n.get_text().unwrap().to_str().unwrap(),
    )
}

#[test]
fn record_page_notice_round_trips_with_and_without() {
    assert_eq!(notice_of(&write(None)), None);
    let n = Notice::not_set_up_yet();
    assert_eq!(notice_of(&write(Some(&n))), Some(n));
}

/// A reader that ignores `notice` (the old one) reads the rest of a noticed page unchanged.
#[test]
fn a_reader_that_ignores_the_notice_reads_the_page() {
    let bytes = write(Some(&Notice::not_set_up_yet()));
    let msg = read(&bytes);
    let page = msg.get_root::<record_page::Reader<'_>>().unwrap();
    assert_eq!(page.get_total(), 7);
    assert_eq!(page.get_records().unwrap().len(), 0);
}

/// A bad notice on the wire is no notice (tolerant reader), the page still reads.
#[test]
fn a_malformed_notice_on_the_wire_reads_as_none() {
    let mut msg = capnp::message::Builder::new_default();
    {
        let mut page = msg.init_root::<record_page::Builder<'_>>();
        let mut out = page.reborrow().init_notice();
        out.set_kind("NOT A WORD");
        out.set_text("common.not-set-up-yet");
    }
    assert_eq!(
        notice_of(&capnp::serialize::write_message_to_words(&msg)),
        None
    );
}

/// The old slots keep their place, only the end grows (pointer section 2 -> 3): an old reader skips the new pointer.
#[test]
fn the_old_fields_keep_their_place_and_only_the_end_grows() {
    let size = <record_page::Owned as capnp::traits::OwnedStruct>::Builder::STRUCT_SIZE;
    assert_eq!((size.data, size.pointers), (3, 3));
}
