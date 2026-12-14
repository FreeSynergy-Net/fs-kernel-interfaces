//! The check of a tree before it is shown.
//!
//! Pattern: Template Method (one pass over the tree: every node kind and every field is looked at once).

use crate::refuse;
use crate::vocabulary::{field, kind};
use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::object::Node;

const KINDS: [&str; 7] = [
    kind::GROUP,
    kind::MODEL,
    kind::MARKER,
    kind::GENERATED,
    kind::SHAPE,
    kind::CAMERA,
    kind::LIGHT,
];

/// `Ok` if the engine has a builder for every node and every field of the tree can be read.
///
/// # Errors
/// `unsupported` for a kind without a builder, `invalid` for a `scene.place` that is not ten numbers.
#[allow(clippy::result_large_err)]
pub(super) fn check(node: &Node) -> Result<(), Refusal> {
    if !KINDS.contains(&node.kind.as_str()) {
        return Err(refuse::unsupported(&node.kind));
    }
    for v in node.values.iter().filter(|v| v.path == field::PLACE) {
        let numbers = v
            .text
            .split_whitespace()
            .filter(|n| n.parse::<f32>().is_ok());
        if numbers.count() != 10 || v.text.split_whitespace().count() != 10 {
            return Err(refuse::invalid(&format!("{}: {}", field::PLACE, v.text)));
        }
    }
    node.children.iter().try_for_each(check)
}
