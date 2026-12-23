//! The forms wire of `layouts.capnp` carries the view switch (appended only, 0.9.0): `Frame.name @5` and `Frame.titleKey @6`
//! (a frame as a child of its parent), `Block.name @8` (a block as a child of its frame) and `Value.setting @4` (the structured
//! reference `active = { setting = "program.x.y" }`). Pattern: Specification of the wire rule "append only, read tolerantly".
//!
//! The schema before is kept as generated code in `compat/layouts_v0_8_7_capnp.rs` (the old writer makes the golden layout,
//! the old reader reads the new bytes). Rule for `Value`: a reader of the older schema reads the new member as
//! `which() == Err(NotInSchema(4))`, never as `text`; the new reader keeps `setting` apart from `text` (no silent mapping).

use fs_kernel_interfaces::layouts_capnp as new;
#[allow(unused_imports)]
// the frozen generated code below refers to `crate::common_capnp` and `crate::bind_capnp`
use fs_kernel_interfaces::{bind_capnp, common_capnp};

#[path = "compat/layouts_v0_8_7_capnp.rs"]
#[allow(clippy::all, clippy::pedantic, unused_parens, dead_code, missing_docs)]
mod layouts_capnp;
use layouts_capnp as old;

use capnp::message::{Builder, ReaderOptions};
use capnp::traits::HasStructSize;

fn size<T: capnp::traits::OwnedStruct>() -> (u16, u16) {
    let s = <T as capnp::traits::OwnedStruct>::Builder::STRUCT_SIZE;
    (s.data, s.pointers)
}

fn read(bytes: &[u8]) -> capnp::message::Reader<capnp::serialize::OwnedSegments> {
    capnp::serialize::read_message(&mut &bytes[..], ReaderOptions::new()).unwrap()
}

/// A page: root frame `window` (`active = { setting = ... }`) holding a frame child `switch` with a title key and a block `list`.
fn new_page(setting: bool) -> Vec<u8> {
    let mut msg = Builder::new_default();
    {
        let page = msg.init_root::<new::page::Builder<'_>>();
        let mut places = page.init_places(1);
        let mut root = places.reborrow().get(0).init_frame();
        root.set_frame("window");
        let mut attrs = root.reborrow().init_set(1);
        let mut attr = attrs.reborrow().get(0);
        attr.set_name("active");
        if setting {
            attr.init_value().set_setting("program.x.y");
        } else {
            attr.init_value().set_text("list");
        }
        let mut kids = root.init_children(2);
        let mut sw = kids.reborrow().get(0).init_frame();
        sw.set_frame("tabs");
        sw.set_name("switch");
        sw.set_title_key("views.title");
        let mut block = kids.get(1).init_block();
        block.set_block("table");
        block.set_name("list");
    }
    capnp::serialize::write_message_to_words(&msg)
}

/// The same page as the schema before wrote it (the golden): no names, no title key, `active` as text.
fn old_page() -> Vec<u8> {
    let mut msg = Builder::new_default();
    {
        let page = msg.init_root::<old::page::Builder<'_>>();
        let mut places = page.init_places(1);
        let mut root = places.reborrow().get(0).init_frame();
        root.set_frame("window");
        let mut attrs = root.reborrow().init_set(1);
        let mut attr = attrs.reborrow().get(0);
        attr.set_name("active");
        attr.init_value().set_text("list");
        let mut kids = root.init_children(2);
        let mut sw = kids.reborrow().get(0).init_frame();
        sw.set_frame("tabs");
        let mut block = kids.get(1).init_block();
        block.set_block("table");
    }
    capnp::serialize::write_message_to_words(&msg)
}

fn s(r: capnp::Result<capnp::text::Reader<'_>>) -> String {
    r.unwrap().to_str().unwrap().to_owned()
}

#[test]
fn a_layout_with_a_view_switch_makes_the_round_trip() {
    let bytes = new_page(true);
    let msg = read(&bytes);
    let page = msg.get_root::<new::page::Reader<'_>>().unwrap();
    let root = match page.get_places().unwrap().get(0).which().unwrap() {
        new::place_node::Which::Frame(f) => f.unwrap(),
        new::place_node::Which::Block(_) => panic!("root must be a frame"),
    };
    assert_eq!(s(root.get_frame()), "window");
    let attr = root.get_set().unwrap().get(0);
    assert_eq!(s(attr.get_name()), "active");
    match attr.get_value().unwrap().which().unwrap() {
        new::value::Which::Setting(v) => assert_eq!(s(v), "program.x.y"),
        _ => panic!("the setting variant must stay a setting"),
    }
    let kids = root.get_children().unwrap();
    let new::place_node::Which::Frame(sw) = kids.get(0).which().unwrap() else {
        panic!("first child must be a frame")
    };
    let sw = sw.unwrap();
    assert_eq!(s(sw.get_name()), "switch");
    assert_eq!(s(sw.get_title_key()), "views.title");
    assert_eq!(s(sw.get_frame()), "tabs");
    let new::place_node::Which::Block(block) = kids.get(1).which().unwrap() else {
        panic!("second child must be a block")
    };
    let block = block.unwrap();
    assert_eq!(s(block.get_name()), "list");
    assert_eq!(s(block.get_block()), "table");
}

#[test]
fn setting_and_text_are_two_members() {
    let bytes = new_page(false);
    let msg = read(&bytes);
    let page = msg.get_root::<new::page::Reader<'_>>().unwrap();
    let new::place_node::Which::Frame(root) = page.get_places().unwrap().get(0).which().unwrap()
    else {
        panic!("frame")
    };
    let value = root.unwrap().get_set().unwrap().get(0).get_value().unwrap();
    assert!(matches!(value.which().unwrap(), new::value::Which::Text(_)));
}

#[test]
fn an_old_golden_layout_reads_with_the_new_reader_and_new_fields_are_absent() {
    let bytes = old_page();
    let msg = read(&bytes);
    let page = msg.get_root::<new::page::Reader<'_>>().unwrap();
    let new::place_node::Which::Frame(root) = page.get_places().unwrap().get(0).which().unwrap()
    else {
        panic!("frame")
    };
    let root = root.unwrap();
    assert_eq!(s(root.get_frame()), "window");
    assert_eq!(s(root.get_name()), "");
    assert_eq!(s(root.get_title_key()), "");
    match root
        .get_set()
        .unwrap()
        .get(0)
        .get_value()
        .unwrap()
        .which()
        .unwrap()
    {
        new::value::Which::Text(t) => assert_eq!(s(t), "list"),
        _ => panic!("an old text value stays text"),
    }
    let kids = root.get_children().unwrap();
    let new::place_node::Which::Frame(sw) = kids.get(0).which().unwrap() else {
        panic!("frame")
    };
    let sw = sw.unwrap();
    assert_eq!(
        (s(sw.get_frame()), s(sw.get_name()), s(sw.get_title_key())),
        ("tabs".into(), String::new(), String::new())
    );
    let new::place_node::Which::Block(block) = kids.get(1).which().unwrap() else {
        panic!("block")
    };
    let block = block.unwrap();
    assert_eq!(
        (s(block.get_block()), s(block.get_name())),
        ("table".into(), String::new())
    );
}

#[test]
fn the_old_reader_ignores_the_new_fields_and_refuses_setting() {
    let bytes = new_page(true);
    let msg = read(&bytes);
    let page = msg.get_root::<old::page::Reader<'_>>().unwrap();
    let old::place_node::Which::Frame(root) = page.get_places().unwrap().get(0).which().unwrap()
    else {
        panic!("frame")
    };
    let root = root.unwrap();
    assert_eq!(s(root.get_frame()), "window");
    let attr = root.get_set().unwrap().get(0);
    assert_eq!(s(attr.get_name()), "active");
    // capnp rule for a union member the reader does not know: `which()` fails with NotInSchema(discriminant), the member is
    // never read as another one, and the neighbours stay readable. A reader must treat it as an error (fail closed).
    assert!(matches!(
        attr.get_value().unwrap().which(),
        Err(capnp::NotInSchema(4))
    ));
    let kids = root.get_children().unwrap();
    let old::place_node::Which::Frame(sw) = kids.get(0).which().unwrap() else {
        panic!("frame")
    };
    assert_eq!(s(sw.unwrap().get_frame()), "tabs");
    let old::place_node::Which::Block(block) = kids.get(1).which().unwrap() else {
        panic!("block")
    };
    assert_eq!(s(block.unwrap().get_block()), "table");
}

/// The old pointers keep their place, only the end grows.
#[test]
fn only_the_ends_of_the_structs_grow() {
    assert_eq!(size::<old::frame::Owned>(), (0, 5));
    assert_eq!(size::<new::frame::Owned>(), (0, 7));
    assert_eq!(
        size::<old::block::Owned>().1 + 1,
        size::<new::block::Owned>().1
    );
    assert_eq!(size::<old::block::Owned>().0, size::<new::block::Owned>().0);
    assert_eq!(size::<old::value::Owned>(), size::<new::value::Owned>());
    assert_eq!(
        size::<old::place_node::Owned>(),
        size::<new::place_node::Owned>()
    );
}
