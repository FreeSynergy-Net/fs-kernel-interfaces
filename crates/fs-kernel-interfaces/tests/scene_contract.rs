//! The wire form of `scene.capnp`: an unset answer reads as a failure, and the deepest tree the limits allow is readable with
//! the default reader of the library. Pattern: none (tests).

use capnp::message::{Builder, ReaderOptions};
use fs_kernel_interfaces::formsource_capnp::node;
use fs_kernel_interfaces::scene_capnp::{
    MAX_TREE_DEPTH, engine, frame_answer, frame_error, open_answer, scene_change,
};

#[test]
fn an_unset_answer_is_a_lost_stream() {
    let mut message = Builder::new_default();
    let open = message.init_root::<open_answer::Builder>().into_reader();
    let open_answer::Which::Error(error) = open.which().unwrap() else {
        panic!("an unset `open` answer reads as a swap set");
    };
    assert!(matches!(
        error.unwrap().which().unwrap(),
        frame_error::Which::Lost(_)
    ));

    let mut message = Builder::new_default();
    let frame = message.init_root::<frame_answer::Builder>().into_reader();
    assert!(matches!(
        frame.which().unwrap(),
        frame_answer::Which::Error(_)
    ));
}

fn below(node: node::Builder, depth: u32) {
    if depth == 0 {
        let mut values = node.init_values(1);
        values.reborrow().get(0).set_text("leaf");
        return;
    }
    below(node.init_children(1).get(0), depth - 1);
}

fn depth_of(node: node::Reader) -> u32 {
    let children = node.get_children().unwrap();
    if children.is_empty() {
        let leaf = node.get_values().unwrap().get(0);
        assert_eq!(leaf.get_text().unwrap(), "leaf");
        return 0;
    }
    1 + depth_of(children.get(0))
}

/// The deepest place a tree sits: inside a `put` of the parameters of `change`.
#[test]
fn the_deepest_allowed_tree_is_read_with_the_default_nesting_limit() {
    let mut message = Builder::new_default();
    let params = message.init_root::<engine::change_params::Builder>();
    let put = params.init_changes(1).get(0).init_put();
    below(put.init_node(), MAX_TREE_DEPTH);

    let mut bytes = Vec::new();
    capnp::serialize::write_message(&mut bytes, &message).unwrap();
    let read = capnp::serialize::read_message(&mut bytes.as_slice(), ReaderOptions::new()).unwrap();
    let params = read.get_root::<engine::change_params::Reader>().unwrap();
    let scene_change::Which::Put(put) = params.get_changes().unwrap().get(0).which().unwrap()
    else {
        panic!("not a put");
    };
    assert_eq!(depth_of(put.get_node().unwrap()), MAX_TREE_DEPTH);
}
