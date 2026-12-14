//! `change`: put, replace, remove, in order, each one by itself.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::{Cx, refused};
use super::scenes::{bad_place, group, marker};
use crate::SceneChange;
use fs_kernel_interfaces::module::kinds;

fn put(parent: &str, node: fs_kernel_interfaces::object::Node) -> SceneChange {
    SceneChange::Put {
        parent: parent.to_owned(),
        node,
    }
}

fn remove(id: &str) -> SceneChange {
    SceneChange::Remove { id: id.to_owned() }
}

pub(super) fn rules(cx: &mut Cx<'_>) {
    let Some(mut s) = cx.shown(&group(vec![marker("zzconf-a")]), "change") else {
        return;
    };
    cx.ensure(
        s.change(&[put("", marker("zzconf-b"))]).is_ok(),
        "change: put under the empty parent (the root) is accepted",
    );
    cx.ensure(
        s.change(&[put("zzconf-a", marker("zzconf-a1"))]).is_ok(),
        "change: put under a parent that is on the stage is accepted",
    );
    cx.ensure(
        refused(
            &s.change(&[put("zzconf-nowhere", marker("zzconf-x"))]),
            kinds::NOT_FOUND,
        ),
        "change: a parent that is not on the stage is NotFound",
    );
    cx.ensure(
        refused(&s.change(&[remove("zzconf-x")]), kinds::NOT_FOUND),
        "change: a refused put put nothing",
    );
    cx.ensure(
        refused(&s.change(&[put("", bad_place("zzconf-y"))]), kinds::INVALID),
        "change: a node with an unreadable field is invalid",
    );
    cx.ensure(
        s.change(&[
            put("", marker("zzconf-b")),
            put("zzconf-a", marker("zzconf-b")),
        ])
        .is_ok(),
        "change: a put of an identity that is there replaces the node",
    );
    cx.ensure(
        s.change(&[remove("zzconf-b")]).is_ok(),
        "change: remove takes the node away",
    );
    cx.ensure(
        refused(&s.change(&[remove("zzconf-b")]), kinds::NOT_FOUND),
        "change: a replaced identity was there once, not twice",
    );
    cx.ensure(
        s.change(&[remove("zzconf-a")]).is_ok(),
        "change: remove takes a node with children",
    );
    cx.ensure(
        refused(&s.change(&[remove("zzconf-a1")]), kinds::NOT_FOUND),
        "change: remove takes everything below the node too",
    );
    // In order; the first failure stops the batch, what came before stays, what comes after is not tried.
    let batch = [
        put("", marker("zzconf-first")),
        remove("zzconf-missing"),
        put("", marker("zzconf-last")),
    ];
    cx.ensure(
        refused(&s.change(&batch), kinds::NOT_FOUND),
        "change: the batch ends with the refusal of the failing change",
    );
    cx.ensure(
        s.change(&[remove("zzconf-first")]).is_ok(),
        "change: the changes before the failing one stay applied",
    );
    cx.ensure(
        refused(&s.change(&[remove("zzconf-last")]), kinds::NOT_FOUND),
        "change: the changes after the failing one are not tried",
    );
}
