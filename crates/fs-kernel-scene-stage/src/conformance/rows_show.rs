//! The rows of `Stage::show`, and the small scenes every row builds.
//!
//! Pattern: Strategy - one check per row.

use fs_interfaces::module::{Refusal, Value};
use fs_interfaces::object::Node;

use super::StageFixture;
use super::row::{Checked, Not, hold};
use crate::vocabulary::{field, kind};
use crate::{SceneChange, Stage, refuse};

/// A kind no engine has a builder for.
const NO_SUCH_KIND: &str = "scene.no-such-kind-of-the-kit";

/// A marker with the identity `id`.
pub(super) fn marker(id: &str) -> Node {
    let mut node = Node::new(kind::MARKER, id);
    node.values.push(Value::new(field::OF, "KitThing"));
    node
}

/// A group with `children`.
pub(super) fn group(id: &str, children: Vec<Node>) -> Node {
    let mut node = Node::new(kind::GROUP, id);
    node.children = children;
    node
}

/// The root of every scene of the kit, with `children`.
pub(super) fn scene(children: Vec<Node>) -> Node {
    group("kit-root", children)
}

pub(super) fn shown(stage: &mut dyn Stage, tree: &Node) -> Checked {
    hold(stage.show(tree).is_ok(), "a plain scene is refused")
}

/// Whether the answer is the refusal `wanted` (by kind and status; the detail is the engine's).
pub(super) fn refused(answer: &Result<(), Refusal>, wanted: &Refusal) -> bool {
    answer
        .as_ref()
        .is_err_and(|got| got.kind == wanted.kind && got.status == wanted.status)
}

pub(super) fn remove(stage: &mut dyn Stage, id: &str) -> Result<(), Refusal> {
    stage.change(&[SceneChange::Remove { id: id.into() }])
}

/// The node `id` is on the stage: it can be taken away.
pub(super) fn is_there(stage: &mut dyn Stage, id: &str) -> Checked {
    hold(
        remove(stage, id).is_ok(),
        "a node that was put is not there",
    )
}

/// The node `id` is not on the stage.
pub(super) fn is_gone(stage: &mut dyn Stage, id: &str) -> Checked {
    hold(
        refused(&remove(stage, id), &refuse::not_found("")),
        "a node that is not there is not answered not-found",
    )
}

pub(super) fn plain<F: StageFixture>(f: &mut F) -> Checked {
    shown(f.stage(), &scene(vec![marker("a")]))?;
    is_there(f.stage(), "a")
}

pub(super) fn unknown_kind<F: StageFixture>(f: &mut F) -> Checked {
    let tree = scene(vec![Node::new(NO_SUCH_KIND, "u")]);
    let answer = f.stage().show(&tree);
    hold(
        refused(&answer, &refuse::unsupported("")),
        "a kind without a builder is not answered unsupported",
    )
}

pub(super) fn unreadable<F: StageFixture>(f: &mut F) -> Checked {
    let mut bad = marker("p");
    bad.values.push(Value::new(field::PLACE, "1 two"));
    let answer = f.stage().show(&scene(vec![bad]));
    hold(
        refused(&answer, &refuse::invalid("")),
        "a place without ten numbers is not answered invalid",
    )
}

pub(super) fn all_or_nothing<F: StageFixture>(f: &mut F) -> Checked {
    shown(f.stage(), &scene(vec![marker("a")]))?;
    let bad = scene(vec![marker("b"), Node::new(NO_SUCH_KIND, "u")]);
    if f.stage().show(&bad).is_ok() {
        return Err(Not::Broke("a scene with an unknown kind is shown"));
    }
    is_gone(f.stage(), "b")?;
    is_there(f.stage(), "a")
}

pub(super) fn replaces<F: StageFixture>(f: &mut F) -> Checked {
    shown(f.stage(), &scene(vec![marker("a")]))?;
    shown(f.stage(), &scene(vec![marker("b")]))?;
    is_gone(f.stage(), "a")?;
    is_there(f.stage(), "b")
}
