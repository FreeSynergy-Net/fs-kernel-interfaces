//! `show`: the whole tree, replacing, all or nothing.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::{Cx, refused};
use super::scenes::{bad_place, group, marker, unknown};
use crate::SceneChange;
use fs_kernel_interfaces::module::kinds;

fn remove(id: &str) -> [SceneChange; 1] {
    [SceneChange::Remove { id: id.to_owned() }]
}

pub(super) fn rules(cx: &mut Cx<'_>) {
    let mut stage = cx.fx.stage();
    cx.ensure(
        stage.show(&group(vec![marker("zzconf-a")])).is_ok(),
        "show: a tree of known kinds is accepted",
    );
    cx.ensure(
        stage.change(&remove("zzconf-a")).is_ok(),
        "show: what was shown can be addressed",
    );
    cx.ensure(
        stage.show(&group(vec![marker("zzconf-b")])).is_ok()
            && stage.show(&group(vec![marker("zzconf-c")])).is_ok(),
        "show: showing again is allowed",
    );
    cx.ensure(
        refused(&stage.change(&remove("zzconf-b")), kinds::NOT_FOUND),
        "show: a second tree replaces the first, nothing of the first stays",
    );
    cx.ensure(
        stage.change(&remove("zzconf-c")).is_ok(),
        "show: the second tree is there",
    );

    let mut stage = cx.fx.stage();
    let refusal = stage.show(&group(vec![marker("zzconf-ok"), unknown("zzconf-bad")]));
    cx.ensure(
        refused(&refusal, kinds::UNSUPPORTED),
        "show: a kind without a builder is refused as unsupported",
    );
    cx.ensure(
        refused(&stage.change(&remove("zzconf-ok")), kinds::NOT_FOUND),
        "show: a refused tree is all or nothing, no node of it stays",
    );
    cx.ensure(
        refused(
            &stage.show(&group(vec![bad_place("zzconf-bad")])),
            kinds::INVALID,
        ),
        "show: a field that cannot be read is refused as invalid",
    );
    if let Some(mut shown) = cx.shown(&group(vec![marker("zzconf-keep")]), "show") {
        let refusal = shown.show(&group(vec![marker("zzconf-new"), unknown("zzconf-bad")]));
        cx.ensure(refusal.is_err(), "show: the second, bad tree is refused");
        cx.ensure(
            shown.change(&remove("zzconf-keep")).is_ok(),
            "show: after a refusal the old scene is still there",
        );
        cx.ensure(
            refused(&shown.change(&remove("zzconf-new")), kinds::NOT_FOUND),
            "show: after a refusal nothing of the refused tree is there",
        );
    }
}
