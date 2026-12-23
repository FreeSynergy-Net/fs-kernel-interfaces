//! What the facade tells: [`Event`], and who listens ([`Observer`]).
//!
//! Pattern: Observer (the interface) + Value objects.

use crate::close_reason::CloseReason;
use crate::form::Form;
use crate::names::{ActionId, NoteId};
use crate::remember::RememberKey;

/// What happened to a notification; observers get these.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// Shown (or replaced, with the same id) in these forms.
    Shown {
        /// Its id.
        id: NoteId,
        /// The forms it was shown in.
        forms: Vec<Form>,
    },
    /// The person chose an action.
    Answered {
        /// Its id.
        id: NoteId,
        /// The action.
        action: ActionId,
    },
    /// The answer was remembered as the value of a setting (after `Answered`, before `Closed`).
    Remembered {
        /// Its id.
        id: NoteId,
        /// The setting.
        key: RememberKey,
        /// The value written (the id of the action).
        value: ActionId,
    },
    /// Gone.
    Closed {
        /// Its id.
        id: NoteId,
        /// Why.
        reason: CloseReason,
    },
}

/// Somebody who wants to hear what happens.
pub trait Observer: Send + Sync {
    /// Called after the change, outside every lock: an observer may call the facade again.
    fn on_event(&self, event: &Event);
}

impl<F: Fn(&Event) + Send + Sync> Observer for F {
    fn on_event(&self, event: &Event) {
        self(event);
    }
}
