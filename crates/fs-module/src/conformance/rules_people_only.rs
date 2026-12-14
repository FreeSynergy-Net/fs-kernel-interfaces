//! Rows HR0 to HR6: the undo of a command that only a person may send is for a person only.
//!
//! Pattern: Template Method (fixed rows; the fixture supplies a people-only sample, a control sample and a second seat,
//! see [`PeopleOnlyCase`](crate::PeopleOnlyCase)). `revert` names a change, not a command, so the wrapper asks the
//! module's `command_of` and then the declaration (`admit_revert`): HR1-HR3 hold that over the wire, HR4-HR6 hold the
//! answer of `command_of` itself.

use fs_kernel_interfaces::forms::FORM_SOURCE_LEVEL;
use fs_kernel_interfaces::object::CheckedName;

use super::cx::Cx;
use super::cx_level2::{self as l2, Change, IfAnswer};
use crate::{DeclaredCommand, PeopleOnlyCase, Sample};

const RUN: &str = "conf-run-people-only";
const CONTROL: &str = "HR0 control: the other seat takes back a change of a command that is not people-only (else it \
     is refused for another reason and HR1 proves nothing)";
const RULES: [&str; 6] = [
    "HR1 revert of a people-only command by another seat: forbidden 403, nothing is taken back",
    "HR2 revert of a people-only command by the person: kind Undo with undoes (so HR1 took nothing back)",
    "HR3 revert of that undo by another seat: forbidden 403 (the undo belongs to the same command)",
    "HR4 command_of names the command of the change, of its undo and of the undo of that undo",
    "HR5 command_of of a change that never was is None, not an error",
    "HR6 command_of for a context that may not read the change is None, as for a change that never was",
];

fn skip_from(cx: &mut Cx<'_>, first: usize, why: &str) {
    for rule in &RULES[first..] {
        cx.skip(&format!("{rule}: {why}"));
    }
}

fn change_of(answer: capnp::Result<IfAnswer>) -> Option<Change> {
    answer.ok().filter(|a| !a.failed).and_then(|a| a.change)
}

fn undo_of(answer: capnp::Result<IfAnswer>, made: &Change) -> Option<Change> {
    change_of(answer).filter(|u| u.kind == "Undo" && u.undoes == made.activity)
}

fn forbidden(answer: &capnp::Result<IfAnswer>) -> bool {
    answer.as_ref().is_ok_and(|a| {
        a.failed && a.status == 403 && a.kind == "form-source-forbidden" && a.change.is_none()
    })
}

/// The person sends `s`, if the declaration says about its command what the row needs (`human_only`).
async fn made_by_person(
    cx: &Cx<'_>,
    commands: &[DeclaredCommand],
    s: &Sample,
    human_only: bool,
    step: &str,
) -> Option<Change> {
    if !commands
        .iter()
        .any(|c| c.key.as_str() == s.command && c.human_only == human_only)
    {
        return None;
    }
    let call = (s.command.as_str(), s.record.as_str(), s.args.as_slice());
    change_of(l2::invoke_if(&cx.src, call, "", (RUN, step)).await)
}

/// Rows HR0 to HR6, in this order. They change records and put them back.
pub(crate) async fn people_only(cx: &mut Cx<'_>) {
    if cx.fx.level().min(FORM_SOURCE_LEVEL) < 2 {
        return skip_from(cx, 0, "the service is level 1");
    }
    let commands = cx.fx.commands();
    let Some(case) = cx.fx.people_only_revert() else {
        if commands.iter().any(|c| c.human_only) {
            cx.ensure(
                false,
                "HR1 the module declares a human_only command and brings no people-only case",
            );
            return skip_from(cx, 1, "HR1 failed");
        }
        return skip_from(cx, 0, "no command is declared human_only");
    };
    // What the other seat says about itself changes nothing; a service that wants `introduce` first gets it.
    let _ = l2::introduce(&case.other, "conformance-other-seat", "inst-o", "dev-o").await;

    let taken_back = match made_by_person(cx, &commands, &case.open, false, "s-open").await {
        Some(open) => {
            let undo = l2::revert(&case.other, open.activity, (RUN, "s-open-other")).await;
            undo_of(undo, &open).is_some()
        }
        None => false,
    };
    cx.ensure(taken_back, CONTROL);
    if !taken_back {
        return skip_from(cx, 0, "HR0 failed");
    }

    let Some(made) = made_by_person(cx, &commands, &case.sample, true, "s-made").await else {
        cx.ensure(
            false,
            "HR1 the sample is a command declared human_only that the person can send",
        );
        return skip_from(cx, 1, "HR1 failed");
    };

    let by_other = l2::revert(&case.other, made.activity, (RUN, "s-other")).await;
    cx.ensure(forbidden(&by_other), RULES[0]);

    let mine = l2::revert(&cx.src, made.activity, (RUN, "s-mine")).await;
    let undo = undo_of(mine, &made);
    cx.ensure(undo.is_some(), RULES[1]);
    let Some(undo) = undo else {
        return skip_from(cx, 2, "HR2 failed");
    };

    let redo = l2::revert(&case.other, undo.activity, (RUN, "s-other-redo")).await;
    cx.ensure(forbidden(&redo), RULES[2]);
    command_of_rows(cx, &case, &made, &undo).await;
}

/// The text of a change id, as `ChangeRef::activity` carries it.
fn id_text(id: u128) -> String {
    let h = format!("{id:032x}");
    let (a, b, c) = (&h[..8], &h[8..12], &h[12..16]);
    format!("{a}-{b}-{c}-{}-{}", &h[16..20], &h[20..])
}

/// Rows HR4 to HR6: `made` is the change of the sample, `undo` its undo.
async fn command_of_rows(cx: &mut Cx<'_>, case: &PeopleOnlyCase, made: &Change, undo: &Change) {
    let again = l2::revert(&cx.src, undo.activity, (RUN, "s-mine-redo")).await;
    let redo = undo_of(again, undo);
    let mut named = redo.is_some();
    for change in [Some(made), Some(undo), redo.as_ref()]
        .into_iter()
        .flatten()
    {
        let answer = case
            .command_of(&case.person, &id_text(change.activity))
            .await;
        named &= matches!(answer, Ok(Some(ref c)) if *c == case.sample.command);
    }
    cx.ensure(named, RULES[3]);
    if let Some(redo) = redo {
        // put the record back
        let _ = l2::revert(&cx.src, redo.activity, (RUN, "s-mine-back")).await;
    }

    let mut none = true;
    for never in ["00000000-0000-7000-8000-000000000000", "no change id", ""] {
        none &= matches!(case.command_of(&case.person, never).await, Ok(None));
    }
    cx.ensure(none, RULES[4]);

    let Some(stranger) = &case.stranger else {
        return skip_from(cx, 5, "no context that may not read the change");
    };
    let answer = case.command_of(stranger, &id_text(made.activity)).await;
    cx.ensure(matches!(answer, Ok(None)), RULES[5]);
}
