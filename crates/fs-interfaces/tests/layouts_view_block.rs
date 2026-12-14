//! `View` of `layouts.capnp` carries `block @8` (appended only): the block this view draws at the place that follows the window.
//! Pattern: Specification of the wire rule "append only, read tolerantly".

use capnp::traits::HasStructSize;
use fs_kernel_interfaces::layouts_capnp::view;

fn round_trip(block: Option<&str>) -> String {
    let mut msg = capnp::message::Builder::new_default();
    {
        let mut v = msg.init_root::<view::Builder<'_>>();
        v.set_view("timeline");
        v.set_search_kind("full-text");
        if let Some(block) = block {
            v.set_block(block);
        }
    }
    let bytes = capnp::serialize::write_message_to_words(&msg);
    let msg = capnp::serialize::read_message(&mut &bytes[..], capnp::message::ReaderOptions::new())
        .unwrap();
    let v = msg.get_root::<view::Reader<'_>>().unwrap();
    assert_eq!(v.get_view().unwrap().to_str().unwrap(), "timeline");
    assert_eq!(v.get_search_kind().unwrap().to_str().unwrap(), "full-text");
    v.get_block().unwrap().to_str().unwrap().to_owned()
}

#[test]
fn a_view_with_a_block_makes_the_round_trip() {
    assert_eq!(round_trip(Some("timeline")), "timeline");
}

#[test]
fn a_writer_without_a_block_reads_back_empty() {
    assert_eq!(round_trip(None), "");
}

/// The old pointers keep their place, only the end grows (pointer section 7 -> 8, `block` is the last pointer).
#[test]
fn only_the_end_of_the_struct_grows() {
    let size = <view::Owned as capnp::traits::OwnedStruct>::Builder::STRUCT_SIZE;
    assert_eq!((size.data, size.pointers), (1, 8));
}
