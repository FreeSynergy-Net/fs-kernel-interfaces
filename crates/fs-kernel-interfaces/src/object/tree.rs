//! The tree: a VIEW of the graph from a chosen root, and the renderers that turn it into something to show.
//!
//! Pattern: Composite ([`Node`]) + Strategy in a Registry ([`Renderer`]) - there is no `toText`/`toDraw`/`to3d` on the object; one
//! tree, many renderers (document, draw, 3D scene, book, UML). Deviation: a renderer does not draw. It turns the object tree into a
//! tree in the vocabulary of its target (`kind` = `scene.mesh`, `doc.section` ...); the component of the engine draws that.
//! Storage stays a graph: a node that was already shown above is given as a reference (`id` set, no children), so a cycle ends.

use crate::module::{HiddenField, RecordView, Refusal, Value};

use super::{Disclosure, Keyed, KindName, Object, ObjectRef};

/// Pattern: Composite - one object in the view, with the fields that are given and its children.
/// A record the asker may not see at all is simply ABSENT: it is no node, it is not counted, and `more` never tells that it exists.
/// `hidden` is only for fields of a record that is shown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Node {
    /// The identity of the object; empty for a node that is no object (a renderer's own grouping).
    pub id: String,
    /// The kind of the object (or of the target vocabulary after a renderer). Plain text: nothing is routed by it; to go on
    /// from a node, parse it at the edge ([`AtEdge`](super::AtEdge)).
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

    /// The node of `record` (a `kind`) exactly as the read door gave it: its id, the values that are given and the
    /// fields that are hidden. Nothing is added and nothing is asked again, so the rights of the node are the rights
    /// of the page it came from. `may` (the commands the asker may run) is not part of a view and is left out.
    #[must_use]
    pub fn of_record(kind: &str, record: &RecordView) -> Self {
        Self {
            id: record.id.clone(),
            kind: kind.into(),
            values: record.values.clone(),
            hidden: record.hidden.clone(),
            ..Self::default()
        }
    }

    /// A node that is no object: the grouping of whoever shows `children` (the records of a page as one picture).
    /// It has no id and therefore never `more`: going on is the matter of the page the children came from.
    #[must_use]
    pub fn grouping(kind: &str, children: Vec<Node>) -> Self {
        Self {
            kind: kind.into(),
            children,
            ..Self::default()
        }
    }
}

/// Pattern: Parameter Object - which tree is asked.
///
/// Who answers: the generic door of a module (`fs_rpc::Guarded`), once, from the module's `page` and the relation
/// `= parent <channel>` of the asked form - never the module itself. A form without that relation has trees of depth 0.
/// A flat set of records is no tree: ask `page` and use [`Node::of_record`] and [`Node::grouping`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct TreeAsk {
    /// The kind of the root.
    pub kind: KindName,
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
    /// The tree of `root` for `form`, `depth` levels deep, asking for `asked`.
    #[must_use]
    pub fn new(root: &ObjectRef, form: &str, depth: u32, asked: Disclosure) -> Self {
        Self {
            kind: root.kind().clone(),
            root: root.id().to_owned(),
            form: form.into(),
            depth,
            asked,
            after: String::new(),
        }
    }
}

/// Pattern: Strategy (in a Registry) - turns an object tree into the tree of ONE target ([`Keyed::key`]: `document`, `draw`,
/// `scene3d`, `book`, `uml`). Pure: no reading, no rights (the tree already holds only what is given), no drawing.
///
/// `Send + Sync`: pure and without a connection, so one registry may serve every thread.
pub trait Renderer: Keyed + Send + Sync {
    /// The tree in the vocabulary of the target.
    ///
    /// # Errors
    /// `unsupported`: the renderer cannot show a kind of this tree.
    #[allow(clippy::result_large_err)]
    fn render(&self, tree: &Node) -> Result<Node, Refusal>;
}
