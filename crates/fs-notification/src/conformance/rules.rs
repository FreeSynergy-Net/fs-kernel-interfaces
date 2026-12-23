//! The rules of the outlet.
//!
//! Pattern: Template method (a fixed list of rule groups, each one checked against the outlet under test).

use std::panic::{AssertUnwindSafe, catch_unwind};

use super::fixture::{ObservedOutlet, OutletFixture, Report};
use crate::{
    Action, ActionId, Form, Message, NoteId, Notification, NotificationCode, ParamName, TextName,
};

fn text(name: &str) -> TextName {
    TextName::new(name).expect("a text name")
}

fn id(name: &str) -> NoteId {
    NoteId::new(name).expect("a note id")
}

fn message() -> Notification {
    let title = Message::new(text("kit-title"))
        .with_text(ParamName::new("name").expect("a parameter"), "Maria");
    Notification::tell(title)
}

fn question() -> Notification {
    let ask = |name: &str| {
        Action::new(
            ActionId::new(name).expect("an action id"),
            Message::new(text(&format!("kit-button-{name}"))),
        )
    };
    Notification::ask(
        Message::new(text("kit-question")),
        vec![ask("now"), ask("later")],
    )
    .expect("a question with two buttons")
}

/// Runs `body`; a panic of the outlet is a failure of `rule`.
fn guarded(report: &mut Report, rule: &str, body: impl FnOnce(&mut Report)) {
    if catch_unwind(AssertUnwindSafe(|| body(report))).is_err() {
        report.fail(rule, Some("the object under test panicked"));
    }
}

/// The ids shown in `form`, or `None` (then the rule says "cannot verify").
fn looks(
    report: &mut Report,
    rule: &str,
    outlet: &dyn ObservedOutlet,
    form: Form,
) -> Option<Vec<NoteId>> {
    let got = outlet.shown(form);
    if got.is_none() {
        report.cannot_verify(rule);
    }
    got
}

/// Run ALL rules against the outlets of `fixture`.
pub fn run_outlet_conformance(fixture: &dyn OutletFixture) -> Report {
    let mut report = Report::default();
    forms_rule(&mut report, fixture);
    taking_rules(&mut report, fixture);
    replace_rule(&mut report, fixture);
    close_rules(&mut report, fixture);
    report
}

fn forms_rule(report: &mut Report, fixture: &dyn OutletFixture) {
    let rule = "outlet: offers at least one form, none twice";
    guarded(report, rule, |report| {
        let outlet = fixture.outlet();
        let forms = outlet.forms();
        let twice = forms
            .iter()
            .enumerate()
            .any(|(i, f)| forms[..i].contains(f));
        report.ensure(!forms.is_empty() && !twice, rule);
    });
}

fn taking_rules(report: &mut Report, fixture: &dyn OutletFixture) {
    let message_rule = "outlet: takes a message in every form it offers";
    let question_rule = "outlet: takes a question in every form it offers";
    let masked_rule = "outlet: takes the masked message of the system form";
    guarded(report, message_rule, |report| {
        let outlet = fixture.outlet();
        for form in outlet.forms().to_vec() {
            let done = outlet.show(form, &id("kit-1"), &message());
            report.ensure(done.is_ok(), message_rule);
        }
    });
    guarded(report, question_rule, |report| {
        let outlet = fixture.outlet();
        for form in outlet.forms().to_vec() {
            let done = outlet.show(form, &id("kit-1"), &question());
            report.ensure(done.is_ok(), question_rule);
        }
    });
    guarded(report, masked_rule, |report| {
        let outlet = fixture.outlet();
        if outlet.forms().contains(&Form::System) {
            let done = outlet.show(Form::System, &id("kit-1"), &message().redacted());
            report.ensure(done.is_ok(), masked_rule);
        }
    });
    guarded(
        report,
        "outlet: a form it does not offer is refused",
        |report| {
            let rule = "outlet: a form it does not offer is refused";
            let outlet = fixture.outlet();
            let missing = [Form::Toast, Form::Modal, Form::System]
                .into_iter()
                .find(|f| !outlet.forms().contains(f));
            match missing {
                Some(form) => {
                    let refused = outlet.show(form, &id("kit-1"), &message());
                    report.ensure(
                        refused.is_err_and(|e| e.code() == NotificationCode::ShowFailed),
                        rule,
                    );
                }
                None => report.skip(rule),
            }
        },
    );
}

fn replace_rule(report: &mut Report, fixture: &dyn OutletFixture) {
    let rule = "outlet: a second show under the same id replaces, never doubles";
    guarded(report, rule, |report| {
        let outlet = fixture.outlet();
        let Some(form) = outlet.forms().first().copied() else {
            report.fail(rule, Some("no form"));
            return;
        };
        let first = outlet.show(form, &id("kit-1"), &message());
        let second = outlet.show(form, &id("kit-1"), &question());
        report.ensure(first.is_ok() && second.is_ok(), rule);
        if let Some(shown) = looks(report, rule, &*outlet, form) {
            report.ensure(shown == [id("kit-1")], rule);
        }
    });
}

fn close_rules(report: &mut Report, fixture: &dyn OutletFixture) {
    let away = "outlet: close takes exactly that notification away";
    let idem = "outlet: close of an unknown id or a second close is no mistake";
    guarded(report, away, |report| {
        let outlet = fixture.outlet();
        let Some(form) = outlet.forms().first().copied() else {
            report.fail(away, Some("no form"));
            return;
        };
        let shown = outlet.show(form, &id("kit-1"), &message()).is_ok()
            && outlet.show(form, &id("kit-2"), &message()).is_ok();
        outlet.close(form, &id("kit-1"));
        report.ensure(shown, away);
        if let Some(left) = looks(report, away, &*outlet, form) {
            report.ensure(left == [id("kit-2")], away);
        }
    });
    guarded(report, idem, |report| {
        let outlet = fixture.outlet();
        let Some(form) = outlet.forms().first().copied() else {
            report.fail(idem, Some("no form"));
            return;
        };
        outlet.close(form, &id("kit-never"));
        let shown = outlet.show(form, &id("kit-1"), &message()).is_ok();
        outlet.close(form, &id("kit-1"));
        outlet.close(form, &id("kit-1"));
        report.ensure(shown, idem);
        if let Some(left) = looks(report, idem, &*outlet, form) {
            report.ensure(left.is_empty(), idem);
        }
    });
}
