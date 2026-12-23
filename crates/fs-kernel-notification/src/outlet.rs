//! The port [`Outlet`]: where a notification is shown. The core knows no window and no operating system; a frontend (toast, modal)
//! and a system adapter each implement this one trait (ADR 0106 point 5; A3 and A2 of the cut).
//!
//! Pattern: Port and Adapter (Strategy). An outlet says which [`Form`]s it can show; the rule (the facade's policy) chooses the
//! forms, the facade hands the notification to every outlet that has a chosen form.

use fs_kernel_types::coded::Coded;

use crate::codes::NotificationCode;
use crate::form::Form;
use crate::names::NoteId;
use crate::notification::Notification;

/// A place that shows notifications.
pub trait Outlet: Send + Sync {
    /// The forms this outlet can show.
    fn forms(&self) -> &[Form];

    /// Shows (or, for an id that is shown already, replaces) the notification in this form. The texts of a
    /// [`Form::System`] call arrive without parameters.
    ///
    /// # Errors
    /// Any `show-failed` or other code; the facade tries the other outlets and the other forms.
    fn show(
        &self,
        form: Form,
        id: &NoteId,
        notification: &Notification,
    ) -> Result<(), Coded<NotificationCode>>;

    /// Takes it away again (closed, expired, answered elsewhere). Idempotent: an id that is not shown is no mistake.
    fn close(&self, form: Form, id: &NoteId);
}
