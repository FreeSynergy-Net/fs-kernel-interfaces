//! The rules of the outlet against the fake, and mutants that must turn the rules red.
//!
//! Pattern: Decorator (an object around the fake outlet that breaks ONE rule). Red when the fake breaks a rule, or when the rules
//! stop noticing a broken one.

use fs_kernel_notification::conformance::{
    FakeOutlet, ObservedOutlet, OutletFixture, run_outlet_conformance,
};
use fs_kernel_notification::{Form, NoteId, Notification, NotificationCode, Outlet};
use fs_kernel_types::coded::Coded;

#[test]
fn the_fake_passes_every_rule() {
    let report = run_outlet_conformance(&Fixture(Fault::None));
    assert!(report.failures().is_empty(), "{:#?}", report.failures());
    assert!(
        report.checked() >= 13,
        "only {} checks ran",
        report.checked()
    );
    assert!(report.skipped().is_empty(), "{:#?}", report.skipped());
    assert_eq!(
        report.unverifiable().len(),
        0,
        "{:#?}",
        report.unverifiable()
    );
}

#[derive(Clone, Copy)]
enum Fault {
    None,
    NoForms,
    FormTwice,
    RefusesQuestion,
    DoublesOnReplace,
    CloseKeepsAll,
    CloseDropsAll,
    PanicsOnUnknownClose,
    RefusesMaskedSystem,
    AcceptsForeignForm,
    Opaque,
}

/// The fake, with one thing changed.
struct Broken {
    fake: FakeOutlet,
    fault: Fault,
    forms: Vec<Form>,
    extra: std::sync::Mutex<Vec<(Form, NoteId)>>,
}

impl Outlet for Broken {
    fn forms(&self) -> &[Form] {
        &self.forms
    }

    fn show(
        &self,
        form: Form,
        id: &NoteId,
        n: &Notification,
    ) -> Result<(), Coded<NotificationCode>> {
        match self.fault {
            Fault::RefusesQuestion if n.is_question() => {
                return Err(Coded::new(NotificationCode::ShowFailed));
            }
            Fault::RefusesMaskedSystem if form == Form::System && n.title.params().count() > 0 => {
                return Err(Coded::new(NotificationCode::ShowFailed));
            }
            Fault::DoublesOnReplace => self.extra.lock().unwrap().push((form, id.clone())),
            _ => {}
        }
        self.fake.show(form, id, n)
    }

    fn close(&self, form: Form, id: &NoteId) {
        match self.fault {
            Fault::CloseKeepsAll => {}
            Fault::CloseDropsAll => {
                for other in self.fake.shown(form).unwrap_or_default() {
                    self.fake.close(form, &other);
                }
            }
            Fault::PanicsOnUnknownClose
                if !self.fake.shown(form).unwrap_or_default().contains(id) =>
            {
                panic!("an unknown id");
            }
            _ => self.fake.close(form, id),
        }
    }
}

impl ObservedOutlet for Broken {
    fn shown(&self, form: Form) -> Option<Vec<NoteId>> {
        if matches!(self.fault, Fault::Opaque) {
            return None;
        }
        let mut ids = self.fake.shown(form)?;
        for (f, id) in self.extra.lock().unwrap().iter() {
            if *f == form {
                ids.push(id.clone());
            }
        }
        Some(ids)
    }
}

struct Fixture(Fault);

impl OutletFixture for Fixture {
    fn outlet(&self) -> Box<dyn ObservedOutlet> {
        // two forms offered, the third (a modal) is the one that must be refused
        let offered = [Form::Toast, Form::System];
        let (forms, behind): (Vec<Form>, Vec<Form>) = match self.0 {
            Fault::NoForms => (vec![], offered.to_vec()),
            Fault::FormTwice => (vec![Form::Toast, Form::Toast], offered.to_vec()),
            // it offers a toast only but takes anything
            Fault::AcceptsForeignForm => (
                vec![Form::Toast],
                vec![Form::Toast, Form::Modal, Form::System],
            ),
            _ => (offered.to_vec(), offered.to_vec()),
        };
        Box::new(Broken {
            fake: FakeOutlet::new(&behind),
            fault: self.0,
            forms,
            extra: std::sync::Mutex::default(),
        })
    }
}

fn red(fault: Fault, rule_part: &str) {
    let report = run_outlet_conformance(&Fixture(fault));
    assert!(
        report
            .failures()
            .iter()
            .any(|f| f.rule().contains(rule_part)),
        "the rules did not notice: {rule_part}; failures: {:#?}",
        report.failures()
    );
}

#[test]
fn a_broken_outlet_is_noticed() {
    red(Fault::NoForms, "offers at least one form");
    red(Fault::FormTwice, "none twice");
    red(Fault::RefusesQuestion, "takes a question");
    red(Fault::RefusesMaskedSystem, "masked message");
    red(Fault::DoublesOnReplace, "replaces, never doubles");
    red(Fault::CloseKeepsAll, "close takes exactly");
    red(Fault::CloseDropsAll, "close takes exactly");
    red(Fault::PanicsOnUnknownClose, "no mistake");
    red(Fault::AcceptsForeignForm, "does not offer is refused");
}

#[test]
fn an_outlet_that_cannot_be_looked_into_is_never_a_pass() {
    let report = run_outlet_conformance(&Fixture(Fault::Opaque));
    assert!(report.failures().is_empty(), "{:#?}", report.failures());
    assert!(
        !report.unverifiable().is_empty(),
        "nothing said 'cannot verify'"
    );
}
