//! Pattern: Strategy (one entry of the renderer registry) - object tree in, scene tree out.
//!
//! The renderer `scene3d`: object tree in, scene tree out.

use std::collections::BTreeSet;

use fs_kernel_interfaces::module::{Refusal, Value};
use fs_kernel_interfaces::object::{Node, Renderer};
use fs_kernel_registry::Keyed;

use crate::vocabulary::{RENDERER, field, kind};

/// Pattern: Strategy (one entry of the renderer registry) - turns any object tree into a scene tree.
///
/// It knows no object kind. What an object looks like is said by the module that owns it, through the scene fields it gives for
/// the form [`crate::vocabulary::FORM`]; what the owner does not give (a person who shares no avatar) simply is not there, and the
/// object is shown as a neutral marker. So the rights are kept without this renderer ever looking at them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Scene3d;

impl Keyed for Scene3d {
    fn key(&self) -> &str {
        RENDERER
    }
}

impl Renderer for Scene3d {
    fn render(&self, tree: &Node) -> Result<Node, Refusal> {
        let mut seen = BTreeSet::new();
        Ok(scene_node(tree, &mut seen).unwrap_or_else(|| Node::new(kind::GROUP, "")))
    }
}

/// One object as a scene node, or `None` if this object was already shown (the storage is a graph; a second visit is left out).
fn scene_node(object: &Node, seen: &mut BTreeSet<String>) -> Option<Node> {
    if !object.id.is_empty() && !seen.insert(object.id.clone()) {
        return None;
    }
    let given = |path: &str| {
        object
            .values
            .iter()
            .find(|v| v.path == path)
            .map(|v| v.text.as_str())
    };

    let mut node = Node::new(
        scene_kind(given(field::KIND), given(field::MODEL)),
        &object.id,
    );
    node.role.clone_from(&object.role);
    node.more.clone_from(&object.more);
    node.values = object
        .values
        .iter()
        .filter(|v| v.path.starts_with(field::PREFIX) && v.path != field::OF)
        .cloned()
        .collect();
    node.values.push(Value::new(field::OF, &object.kind));
    if given(field::KIND).is_none() && given(field::LABEL).is_none() {
        node.values.push(Value::new(
            field::LABEL,
            given("name").unwrap_or(&object.kind),
        ));
    }
    node.children = object
        .children
        .iter()
        .filter_map(|child| scene_node(child, seen))
        .collect();
    Some(node)
}

/// The scene kind of an object: what the module says it is, else a model if it names one, else the neutral marker.
fn scene_kind<'a>(said: Option<&'a str>, model: Option<&str>) -> &'a str {
    said.unwrap_or(if model.is_some() {
        kind::MODEL
    } else {
        kind::MARKER
    })
}
