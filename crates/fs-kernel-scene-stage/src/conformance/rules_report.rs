//! What the engine reports: `signals` (oldest first, none lost, none twice, a page at a time) and `anchors`.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::Cx;
use super::scenes::{group, marker};
use crate::vocabulary::signal;
use crate::{SceneChange, Signal};

const MANY: usize = 150;

fn signal_n(n: usize) -> Signal {
    Signal {
        key: signal::PICKED.to_owned(),
        node: format!("zzconf-n{n}"),
        of: "Zz".to_owned(),
        ..Signal::default()
    }
}

pub(super) fn rules(cx: &mut Cx<'_>) {
    let mut stage = cx.fx.stage();
    cx.ensure(
        stage.signals().is_empty(),
        "signals: a new stage reports nothing",
    );
    let (first, second) = (signal_n(0), signal_n(1));
    if cx.cause(
        stage.as_mut(),
        &first,
        "signals: the fixture cannot cause a signal",
    ) && cx.cause(
        stage.as_mut(),
        &second,
        "signals: the fixture cannot cause a signal",
    ) {
        cx.ensure(
            stage.signals() == vec![first, second],
            "signals: what happened, oldest first",
        );
        cx.ensure(
            stage.signals().is_empty(),
            "signals: nothing is delivered twice",
        );
        let mut all = Vec::new();
        let mut caused = true;
        for n in 0..MANY {
            caused &= cx.cause(stage.as_mut(), &signal_n(n), "signals: many signals");
        }
        if caused {
            for _ in 0..MANY {
                let page = stage.signals();
                if page.is_empty() {
                    break;
                }
                all.extend(page);
            }
            cx.ensure(
                all == (0..MANY).map(signal_n).collect::<Vec<_>>(),
                "signals: a page at a time, none lost, none twice, in order",
            );
            cx.ensure(
                stage.signals().is_empty(),
                "signals: nothing is left after the last page",
            );
        }
    }
    anchors(cx);
}

fn anchors(cx: &mut Cx<'_>) {
    let mut stage = cx.fx.stage();
    cx.ensure(stage.anchors().is_empty(), "anchors: a new stage has none");
    let tree = group(vec![marker("zzconf-a"), marker("zzconf-b")]);
    let Some(mut shown) = cx.shown(&tree, "anchors") else {
        return;
    };
    let named = ["zzconf-a", "zzconf-b", super::scenes::ROOT];
    let anchors = shown.anchors();
    cx.ensure(
        anchors.iter().all(|a| named.contains(&a.node.as_str())),
        "anchors: only nodes that were shown",
    );
    cx.ensure(
        anchors.iter().all(|a| a.node != super::scenes::ROOT),
        "anchors: only labelled nodes (the unlabelled root has none)",
    );
    let mut ids: Vec<&str> = anchors.iter().map(|a| a.node.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    cx.ensure(ids.len() == anchors.len(), "anchors: one per node");
    cx.ensure(
        anchors.iter().all(|a| {
            a.x.is_finite() && a.y.is_finite() && a.distance.is_finite() && a.distance >= 0.0
        }),
        "anchors: finite places and a distance of zero or more",
    );
    let changed = shown.change(&[SceneChange::Remove {
        id: "zzconf-a".to_owned(),
    }]);
    cx.ensure(changed.is_ok(), "anchors: setup, remove a node");
    cx.ensure(
        shown
            .anchors()
            .iter()
            .all(|a| named.contains(&a.node.as_str())),
        "anchors: after a change still only nodes that were shown",
    );
}
