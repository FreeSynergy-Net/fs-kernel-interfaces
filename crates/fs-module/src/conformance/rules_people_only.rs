//! Rows HR1 to HR3: the undo of a command that only a person may send is for a person only.
//!
//! Pattern: Template Method (fixed rows; the fixture supplies a people-only sample and a second seat, see
//! [`PeopleOnlyCase`](crate::PeopleOnlyCase)). `revert` names a change, not a command, so the door cannot ask the
//! declaration of the command that is taken back: every module with `revert` answers these rows itself.

use fs_interfaces::forms::FORM_SOURCE_LEVEL;

use super::cx::Cx;
use super::cx_level2::{self as l2, Change, IfAnswer};

const RUN: &str = "conf-run-people-only";
const RULES: [&str; 3] = [
    "HR1 revert of a people-only command by another seat: forbidden 403, nothing is taken back",
    "HR2 revert of a people-only command by the person: kind Undo with undoes (so HR1 took nothing back)",
    "HR3 revert of that undo by another seat: forbidden 403 (the undo belongs to the same command)",
];

fn skip_from(cx: &mut Cx<'_>, first: usize, why: &str) {
    for rule in &RULES[first..] {
        cx.skip(&format!("{rule}: {why}"));
    }
}

fn change_of(answer: capnp::Result<IfAnswer>) -> Option<Change> {
    answer.ok().filter(|a| !a.failed).and_then(|a| a.change)
}

fn forbidden(answer: &capnp::Result<IfAnswer>) -> bool {
    answer.as_ref().is_ok_and(|a| {
        a.failed && a.status == 403 && a.kind == "form-source-forbidden" && a.change.is_none()
    })
}

/// Rows HR1 to HR3, in this order. They change one record and put it back.
pub(crate) async fn people_only(cx: &mut Cx<'_>) {
    if cx.fx.level().min(FORM_SOURCE_LEVEL) < 2 {
        return skip_from(cx, 0, "the service is level 1");
    }
    let Some(case) = cx.fx.people_only_revert() else {
        return skip_from(cx, 0, "not declared");
    };
    let s = &case.sample;
    let declared = cx
        .fx
        .commands()
        .iter()
        .any(|c| c.key == s.command && c.human_only);
    let call = (s.command.as_str(), s.record.as_str(), s.args.as_slice());
    let made = if declared {
        change_of(l2::invoke_if(&cx.src, call, "", (RUN, "s-made")).await)
    } else {
        None
    };
    let Some(made) = made else {
        cx.ensure(
            false,
            "HR1 the sample is a command declared human_only that the person can send",
        );
        return skip_from(cx, 1, "HR1 failed");
    };
    // What the other seat says about itself changes nothing; a service that wants `introduce` first gets it.
    let _ = l2::introduce(&case.other, "conformance-other-seat", "inst-o", "dev-o").await;

    let by_other = l2::revert(&case.other, made.activity, (RUN, "s-other")).await;
    cx.ensure(forbidden(&by_other), RULES[0]);

    let undo = change_of(l2::revert(&cx.src, made.activity, (RUN, "s-mine")).await)
        .filter(|u| u.kind == "Undo" && u.undoes == made.activity);
    cx.ensure(undo.is_some(), RULES[1]);
    let Some(undo) = undo else {
        return skip_from(cx, 2, "HR2 failed");
    };

    let redo = l2::revert(&case.other, undo.activity, (RUN, "s-other-redo")).await;
    cx.ensure(forbidden(&redo), RULES[2]);
}
