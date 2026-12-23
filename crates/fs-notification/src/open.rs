//! What is open and how a notification ended.
//!
//! Pattern: Value objects (the state the facade keeps and hands out; time is the clock handed in, never read here).

use crate::close_reason::CloseReason;
use crate::form::Form;
use crate::names::{ActionId, NoteId};
use crate::notification::Notification;
use crate::offer::Offer;

/// An open notification, as the facade keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Open {
    /// Its id.
    pub id: NoteId,
    /// What was shown.
    pub notification: Notification,
    /// The forms it was shown in.
    pub forms: Vec<Form>,
    /// When it expires (ms of the clock handed in), or `None` for until it is closed.
    pub deadline_ms: Option<u64>,
    /// The box "remember" as it is offered (`Some(Offer::Yes{..})`): the data for a frontend, which draws it. `None` = no box.
    pub offer: Option<Offer>,
}

/// How a notification ended, readable by its id after it is gone: the answer to a question is the state of the notification, not
/// only an event (ADR 0106: the answer is an activity on the notification).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// Why it ended.
    pub reason: CloseReason,
    /// The action the person chose, for a question that was answered.
    pub answer: Option<ActionId>,
}
