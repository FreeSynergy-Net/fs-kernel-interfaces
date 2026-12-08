//! The rows of `Stage::change`, `Stage::signals` and `Stage::anchors`.
//!
//! Pattern: Strategy - one check per row.

use fs_conformance::Need;
use fs_interfaces::module::Value;

use super::row::{Checked, Not, hold};
use super::rows_show::{group, is_gone, is_there, marker, refused, scene, shown};
use super::{Provoked, StageFixture};
use crate::vocabulary::{field, signal};
use crate::{SceneChange, refuse};

fn put(parent: &str, node: fs_interfaces::object::Node) -> SceneChange {
    SceneChange::Put {
        parent: parent.into(),
        node,
    }
}

pub(super) fn addresses<F: StageFixture>(f: &mut F) -> Checked {
    shown(f.stage(), &scene(Vec::new()))?;
    is_gone(f.stage(), "nobody")?;
    let answer = f.stage().change(&[put("nobody", marker("a"))]);
    hold(
        refused(&answer, &refuse::not_found("")),
        "a put under an unknown parent is not answered not-found",
    )?;
    is_gone(f.stage(), "a")
}

pub(super) fn puts<F: StageFixture>(f: &mut F) -> Checked {
    shown(f.stage(), &scene(Vec::new()))?;
    for _ in 0..2 {
        let answer = f.stage().change(&[put("", marker("a"))]);
        hold(answer.is_ok(), "a put under the root is refused")?;
    }
    is_there(f.stage(), "a")?;
    is_gone(f.stage(), "a")
}

pub(super) fn subtree<F: StageFixture>(f: &mut F) -> Checked {
    shown(
        f.stage(),
        &scene(vec![group("g", vec![marker("child")]), marker("beside")]),
    )?;
    is_there(f.stage(), "g")?;
    is_gone(f.stage(), "child")?;
    is_there(f.stage(), "beside")
}

pub(super) fn in_order<F: StageFixture>(f: &mut F) -> Checked {
    shown(f.stage(), &scene(Vec::new()))?;
    let answer = f.stage().change(&[
        put("", marker("before")),
        SceneChange::Remove {
            id: "nobody".into(),
        },
        put("", marker("after")),
    ]);
    hold(
        refused(&answer, &refuse::not_found("")),
        "the failing change is not answered",
    )?;
    is_gone(f.stage(), "after")?;
    is_there(f.stage(), "before")
}

pub(super) fn signals<F: StageFixture>(f: &mut F) -> Checked {
    let node = marker("a");
    shown(f.stage(), &scene(vec![node.clone()]))?;
    let _ = f.stage().signals();
    if f.pick(&node) == Provoked::CannotHere {
        return Err(Not::Missing(Need::new("scene-stage.pick")));
    }
    let first = f.stage().signals();
    let picks = first
        .iter()
        .filter(|s| s.key == signal::PICKED && s.node == "a" && s.of == "KitThing")
        .count();
    hold(
        picks == 1,
        "one pick is not one signal naming node and kind",
    )?;
    let second = f.stage().signals();
    hold(
        second.iter().all(|s| s.key != signal::PICKED),
        "a signal is delivered twice",
    )
}

pub(super) fn anchors<F: StageFixture>(f: &mut F) -> Checked {
    let mut labelled = marker("named");
    labelled.values.push(Value::new(field::LABEL, "Ada"));
    shown(f.stage(), &scene(vec![labelled, marker("plain")]))?;
    if f.draw() == Provoked::CannotHere {
        return Err(Not::Missing(Need::new("scene-stage.draw")));
    }
    let anchored: Vec<String> = f.stage().anchors().into_iter().map(|a| a.node).collect();
    hold(
        anchored == ["named"],
        "the anchors are not exactly the labelled nodes in the picture",
    )?;
    is_there(f.stage(), "named")?;
    let _ = f.draw();
    hold(
        f.stage().anchors().is_empty(),
        "an anchor of a node that is gone",
    )
}
