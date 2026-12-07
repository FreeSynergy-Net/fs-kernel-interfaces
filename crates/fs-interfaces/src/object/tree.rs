//! The tree: a VIEW of the graph from a chosen root, and the renderers that turn it into something to show.
//!
//! Pattern: Composite ([`Node`]) + Strategy in a Registry ([`Renderer`]) - there is no `toText`/`toDraw`/`to3d` on the object; one
//! tree, many renderers (document, draw, 3D scene, book, UML). Deviation: a renderer does not draw. It turns the object tree into a
//! tree in the vocabulary of its target (`kind` = `scene.mesh`, `doc.section` ...); the component of the engine draws that.
//! Storage stays a graph: a node that was already shown above is given as a reference (`id` set, no children), so a cycle ends.

use crate::module::{HiddenField, Refusal, Value};

use super::{Disclosure, Keyed};

/// Pattern: Composite - one object in the view, with the fields that are given and its children.
/// A record the asker may not see at all is simply ABSENT: it is no node, it is not counted, and `more` never tells that it exists.
/// `hidden` is only for fields of a record that is shown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Node {
    /// The identity of the object; empty for a node that is no object (a renderer's own grouping).
    pub id: String,
    /// The kind of the object (or of the target vocabulary after a renderer).
    pub kind: String,
    /// How it hangs on its parent (`member`, `child`, `part`, a field name); empty at the root.
    pub role: String,
    /// The fields that are given: the overlap of the owner's maximum and what was asked.
    pub values: Vec<Value>,
    /// Fields that were asked but are not given, and why.
    pub hidden: Vec<HiddenField>,
    /// The children, in the order of the module.
    pub children: Vec<Node>,
    /// A cursor if there are more children than were given; empty = complete.
    /// A node WITHOUT an id (a renderer's grouping) never carries `more`: its children come complete or the cut is made at the
    /// object above. Going on: a new ask with `root` = this node's `id`, `kind` = its kind and [`TreeAsk::after`] = this cursor.
    pub more: String,
}

impl Node {
    /// A node for the object `id` of `kind`.
    #[must_use]
    pub fn new(kind: &str, id: &str) -> Self {
        Self {
            id: id.into(),
            kind: kind.into(),
            ..Self::default()
        }
    }
}

/// Pattern: Parameter Object - which tree is asked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct TreeAsk {
    /// The kind of the root.
    pub kind: String,
    /// The identity of the root.
    pub root: String,
    /// The form the tree is for (`name@x.y.z`); it names the channels and by them the fields that are asked.
    pub form: String,
    /// How many levels below the root; 0 = the root alone.
    pub depth: u32,
    /// What the asker wants to see. The module meets it with the owner's maximum; the asker never gets more.
    pub asked: Disclosure,
    /// The cursor of [`Node::more`]; empty = from the start. The answer's root is that node again, its children are the next
    /// ones. A cursor is opaque, bound to the asker and the ask (another asker, another root or another `asked` ->
    /// `bad-arguments`), and never tells how many are left. The module keeps its OWN maximum of depth and nodes, whatever is asked.
    pub after: String,
}

impl TreeAsk {
    /// A tree for `form`, `depth` levels deep, asking for `asked`.
    #[must_use]
    pub fn new(form: &str, depth: u32, asked: Disclosure) -> Self {
        Self {
            form: form.into(),
            depth,
            asked,
            ..Self::default()
        }
    }
}

/// Pattern: Strategy (in a Registry) - turns an object tree into the tree of ONE target ([`Keyed::key`]: `document`, `draw`,
/// `scene3d`, `book`, `uml`). Pure: no reading, no rights (the tree already holds only what is given), no drawing.
pub trait Renderer: Keyed {
    /// The tree in the vocabulary of the target.
    ///
    /// # Errors
    /// `unsupported`: the renderer cannot show a kind of this tree.
    #[allow(clippy::result_large_err)]
    fn render(&self, tree: &Node) -> Result<Node, Refusal>;
}
