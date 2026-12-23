//! The fake outlet: what is shown, in memory, as the reference that passes every rule.
//!
//! Pattern: Fake (test double) behind [`Outlet`]. A real outlet draws; this one keeps a list.

use std::sync::{Mutex, PoisonError};

use fs_kernel_types::coded::Coded;

use super::fixture::{ObservedOutlet, OutletFixture};
use crate::{Form, NoteId, Notification, NotificationCode, Outlet};

/// An outlet that offers some forms and keeps what it was given.
#[derive(Debug)]
pub struct FakeOutlet {
    forms: Vec<Form>,
    shown: Mutex<Vec<(Form, NoteId, Notification)>>,
}

impl FakeOutlet {
    /// An outlet that offers these forms.
    #[must_use]
    pub fn new(forms: &[Form]) -> Self {
        Self {
            forms: forms.to_vec(),
            shown: Mutex::default(),
        }
    }

    /// What is shown under this id in this form.
    #[must_use]
    pub fn notification(&self, form: Form, id: &NoteId) -> Option<Notification> {
        let shown = self.shown.lock().unwrap_or_else(PoisonError::into_inner);
        shown
            .iter()
            .find(|(f, i, _)| *f == form && i == id)
            .map(|(_, _, n)| n.clone())
    }
}

impl Outlet for FakeOutlet {
    fn forms(&self) -> &[Form] {
        &self.forms
    }

    fn show(
        &self,
        form: Form,
        id: &NoteId,
        notification: &Notification,
    ) -> Result<(), Coded<NotificationCode>> {
        if !self.forms.contains(&form) {
            return Err(Coded::new(NotificationCode::ShowFailed)
                .with_text(crate::keys::FORM, form.as_str())
                .with_text(crate::keys::KIND, "form-not-offered"));
        }
        let mut shown = self.shown.lock().unwrap_or_else(PoisonError::into_inner);
        match shown.iter_mut().find(|(f, i, _)| *f == form && i == id) {
            Some(entry) => entry.2 = notification.clone(),
            None => shown.push((form, id.clone(), notification.clone())),
        }
        Ok(())
    }

    fn close(&self, form: Form, id: &NoteId) {
        let mut shown = self.shown.lock().unwrap_or_else(PoisonError::into_inner);
        shown.retain(|(f, i, _)| !(*f == form && i == id));
    }
}

impl ObservedOutlet for FakeOutlet {
    fn shown(&self, form: Form) -> Option<Vec<NoteId>> {
        let shown = self.shown.lock().unwrap_or_else(PoisonError::into_inner);
        Some(
            shown
                .iter()
                .filter(|(f, _, _)| *f == form)
                .map(|(_, i, _)| i.clone())
                .collect(),
        )
    }
}

/// The fixture of the fake: an outlet that offers all three forms.
#[derive(Clone, Copy, Debug, Default)]
pub struct FakeOutletFixture;

impl OutletFixture for FakeOutletFixture {
    fn outlet(&self) -> Box<dyn ObservedOutlet> {
        Box::new(FakeOutlet::new(&[Form::Toast, Form::Modal, Form::System]))
    }
}
