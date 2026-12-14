//! The trees the rules show.
//!
//! Pattern: Test data builder.

use crate::vocabulary::{field, kind};
use fs_kernel_interfaces::module::Value;
use fs_kernel_interfaces::object::Node;

/// The identity of the root of every tree of the rules.
pub(crate) const ROOT: &str = "zzconf-root";

/// A labelled marker with an identity.
pub(crate) fn marker(id: &str) -> Node {
    let mut n = Node::new(kind::MARKER, id);
    n.values.push(Value::new(field::LABEL, id));
    n
}

/// A group `ROOT` with these children.
pub(crate) fn group(children: Vec<Node>) -> Node {
    let mut root = Node::new(kind::GROUP, ROOT);
    root.children = children;
    root
}

/// A node of a kind no engine has a builder for.
pub(crate) fn unknown(id: &str) -> Node {
    Node::new("zzconf.no-such-kind", id)
}

/// A marker whose place is not ten numbers.
pub(crate) fn bad_place(id: &str) -> Node {
    let mut n = marker(id);
    n.values.push(Value::new(field::PLACE, "one two three"));
    n
}
