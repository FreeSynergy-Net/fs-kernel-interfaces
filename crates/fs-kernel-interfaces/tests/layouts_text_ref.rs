//! `LayoutDoc` of `layouts.capnp` carries `texts @13` (`TextRef`, appended only): a text row that names a shared text.
//! Pattern: Specification of the wire rule "append only, read tolerantly". Round trip (none, one, several), old bytes, and the
//! guard that only the end of `LayoutDoc` grows, which is what lets an old reader ignore the list.

use capnp::traits::HasStructSize;
use fs_kernel_interfaces::layouts_capnp::{layout_doc, text_ref};

/// A `LayoutDoc` in the shape BEFORE `texts` (1 data word, 12 pointers, all null), `format` 3.
fn old_bytes() -> Vec<u8> {
    let mut bytes = vec![0, 0, 0, 0, 14, 0, 0, 0]; // one segment of 14 words
    bytes.extend([0, 0, 0, 0, 1, 0, 12, 0]); // root: struct, data 1, pointers 12
    bytes.extend([3, 0, 0, 0, 0, 0, 0, 0]); // format
    bytes.extend([0; 12 * 8]);
    bytes
}

fn read(bytes: &[u8]) -> capnp::message::Reader<capnp::serialize::OwnedSegments> {
    capnp::serialize::read_message(&mut &bytes[..], capnp::message::ReaderOptions::new()).unwrap()
}

type Row = (String, String, String, String);

fn row(n: u32) -> Row {
    (
        format!("text:new{n}"),
        format!("new{n}"),
        "common.new".into(),
        if n == 0 {
            String::new()
        } else {
            "our word".into()
        },
    )
}

#[test]
fn none_one_and_several_text_refs_make_the_round_trip() {
    for count in [0, 1, 3] {
        let rows: Vec<Row> = (0..count).map(row).collect();
        let mut msg = capnp::message::Builder::new_default();
        {
            let mut doc = msg.init_root::<layout_doc::Builder<'_>>();
            doc.set_format(5);
            let mut texts = doc.init_texts(count);
            for (i, (elem, key, common, reason)) in (0..).zip(&rows) {
                let mut t = texts.reborrow().get(i);
                t.set_elem(elem.as_str());
                t.set_key(key.as_str());
                t.set_common(common.as_str());
                t.set_reason(reason.as_str());
            }
        }
        let msg = read(&capnp::serialize::write_message_to_words(&msg));
        let doc = msg.get_root::<layout_doc::Reader<'_>>().unwrap();
        let text = |t: capnp::Result<capnp::text::Reader<'_>>| t.unwrap().to_string().unwrap();
        let back: Vec<Row> = doc
            .get_texts()
            .unwrap()
            .iter()
            .map(|t: text_ref::Reader<'_>| {
                (
                    text(t.get_elem()),
                    text(t.get_key()),
                    text(t.get_common()),
                    text(t.get_reason()),
                )
            })
            .collect();
        assert_eq!(back, rows);
        assert_eq!(doc.get_format(), 5);
    }
}

#[test]
fn old_bytes_read_with_no_text_refs() {
    let msg = read(&old_bytes());
    let doc = msg.get_root::<layout_doc::Reader<'_>>().unwrap();
    assert_eq!(doc.get_format(), 3);
    assert_eq!(doc.get_texts().unwrap().len(), 0);
}

/// The old slots keep their place, only the end grows (pointer section 12 -> 13): an old reader skips the new pointer.
#[test]
fn the_old_fields_keep_their_place_and_only_the_end_grows() {
    let size = <layout_doc::Owned as capnp::traits::OwnedStruct>::Builder::STRUCT_SIZE;
    assert_eq!((size.data, size.pointers), (1, 13));
}
