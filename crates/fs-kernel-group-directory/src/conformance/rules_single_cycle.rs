//! Rules: a cycle of the tree is allowed when a `Single` edge makes or closes it; only the member graph is free of
//! cycles.
//!
//! Pattern: Template method (a fixed list of rules; each rule seeds its own data through the trait).

use super::cx::{Cx, err};
use super::fixture::Kind;
use super::rules_mirror::{mirrored, update_of};
use crate::groups::{Error, NestOutcome, NestingMode};

pub(crate) async fn rules(cx: &mut Cx<'_>) {
    single_cycle(cx).await;
    closed_by_single(cx).await;
    mirror(cx).await;
}

/// `a`, `b` both ways and a ring of three, all `Single`: linked, nobody's effective members change, walks end.
async fn single_cycle(cx: &mut Cx<'_>) {
    let (Some(a), Some(b), Some(c)) = (
        cx.group("sc a").await,
        cx.group("sc b").await,
        cx.group("sc c").await,
    ) else {
        return;
    };
    let ids = [a.id, b.id, c.id];
    let mut people = Vec::new();
    for g in ids {
        let Some(p) = cx.person(Kind::Human).await else {
            return;
        };
        cx.member(g, &p).await;
        people.push(p);
    }
    let mut before = Vec::new();
    for g in ids {
        before.push(cx.effective(g).await);
    }
    let both_ways = cx.link(a.id, b.id, NestingMode::Single).await.is_some()
        && cx.link(b.id, a.id, NestingMode::Single).await.is_some();
    cx.ensure(both_ways, "single cycle: Single both ways is allowed");
    cx.link(b.id, c.id, NestingMode::Single).await;
    let closing = cx
        .nest()
        .nesting_effect(c.id, a.id, NestingMode::Single)
        .await;
    cx.ensure(
        closing.is_ok_and(|e| e.groups_affected == 0),
        "single cycle: nesting_effect of the closing edge changes nobody",
    );
    let ring = cx.link(c.id, a.id, NestingMode::Single).await.is_some();
    cx.ensure(ring, "single cycle: a ring of Single edges is allowed");
    for (g, was) in ids.into_iter().zip(&before) {
        cx.ensure(
            &cx.effective(g).await == was,
            "single cycle: no effective members change",
        );
    }
    let others = |v: &[_]| v.len() == 2 && !v.contains(&a.id);
    cx.ensure(
        cx.nest().ancestors(a.id).await.is_ok_and(|v| others(&v))
            && cx.nest().descendants(a.id).await.is_ok_and(|v| others(&v)),
        "single cycle: ancestors and descendants end, each group once, never the asked one",
    );
}

/// A `Single` edge may close a cycle with an arc; turning it into an arc against the other one is refused.
async fn closed_by_single(cx: &mut Cx<'_>) {
    let (Some(a), Some(b)) = (cx.group("cs a").await, cx.group("cs b").await) else {
        return;
    };
    cx.link(a.id, b.id, NestingMode::BottomUp).await;
    let Some(back) = cx.link(b.id, a.id, NestingMode::Single).await else {
        cx.ensure(false, "single cycle: a Single edge may close a cycle");
        return;
    };
    let effect = cx
        .nest()
        .nesting_effect(b.id, a.id, NestingMode::BottomUp)
        .await;
    cx.ensure(
        matches!(err(&effect), Some(Error::Cycle { .. })),
        "mode change: nesting_effect from Single to an arc checks the member graph",
    );
    let changed = cx
        .nest()
        .change_nesting_mode(back.id, back.revision, NestingMode::BottomUp)
        .await;
    cx.ensure(
        matches!(err(&changed), Some(Error::Cycle { .. })),
        "mode change: from Single to an arc against another one is a Cycle",
    );
    // `TopDown` on the way back is the same arc as `BottomUp` on the way there: no cycle in the member graph.
    let same = cx
        .nest()
        .change_nesting_mode(back.id, back.revision, NestingMode::TopDown)
        .await;
    cx.ensure(
        matches!(same, Ok(NestOutcome::Linked(_))),
        "reverse pair: two edges with the same arc are allowed",
    );
}

/// The mirror writes arcs only: a `Single` ring is never nested, one arc from two edges is nested once.
async fn mirror(cx: &mut Cx<'_>) {
    let (Some(mir), Some(dir)) = (cx.fx.mirroring(), cx.fx.directory()) else {
        cx.skip("single cycle: the fixture has no Mirroring or directory");
        return;
    };
    let (Some(a), Some(b), Some(c), Some(d)) = (
        mirrored(cx, "sm a").await,
        mirrored(cx, "sm b").await,
        mirrored(cx, "sm c").await,
        mirrored(cx, "sm d").await,
    ) else {
        return;
    };
    cx.link(a.id, b.id, NestingMode::Single).await;
    cx.link(b.id, a.id, NestingMode::Single).await;
    cx.link(c.id, d.id, NestingMode::BottomUp).await;
    cx.link(d.id, c.id, NestingMode::TopDown).await;
    let Ok(plan) = mir.mirror_plan(dir).await else {
        cx.ensure(false, "single cycle: mirror_plan runs");
        return;
    };
    cx.ensure(
        [a.id, b.id]
            .into_iter()
            .all(|g| update_of(&plan, g).is_none_or(|u| u.2.is_empty())),
        "single cycle: it is never mirrored",
    );
    cx.ensure(
        update_of(&plan, d.id).is_some_and(|u| u.2 == &vec![c.id]),
        "reverse pair: one arc from two edges is nested once",
    );
}
