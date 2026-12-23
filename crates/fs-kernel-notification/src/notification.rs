//! The notification itself: the common core of freedesktop Notifications 1.3, the XDG portal, Windows App Notifications, Android
//! and WHATWG Notifications (ADR 0106 point 1): replaces, urgency, title and body as texts, actions, expiry, category.
//!
//! Pattern: Builder (`Notification::tell(..).urgency(..).expire(..)`) + Value object. Checked when it is shown, so a bad one is a
//! code ([`NotificationCode`]), never a panic.

use fs_kernel_types::coded::Coded;

use crate::codes::{NotificationCode, keys};
use crate::message::Message;
use crate::names::{ActionId, Category, NoteId, Scope};
use crate::remember::Remember;
use crate::urgency::{Expire, Urgency};

/// One button of a notification: an id and its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    /// The id, unique within the notification.
    pub id: ActionId,
    /// The text of the button.
    pub label: Message,
}

impl Action {
    /// An action.
    #[must_use]
    pub fn new(id: ActionId, label: Message) -> Self {
        Self { id, label }
    }
}

/// A message (`tell`) or a question (`ask`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    /// The headline.
    pub title: Message,
    /// The text below it.
    pub body: Option<Message>,
    /// How urgent.
    pub urgency: Urgency,
    /// What kind of notification.
    pub category: Option<Category>,
    /// How long it stays.
    pub expire: Expire,
    /// The buttons. A question needs at least one.
    pub actions: Vec<Action>,
    /// An open notification to replace (same id, new content). An id that is not open is ignored.
    pub replaces: Option<NoteId>,
    /// The occasion it belongs to.
    pub scope: Option<Scope>,
    question: bool,
    remember: Option<Remember>,
}

impl Notification {
    fn base(title: Message, question: bool) -> Self {
        Self {
            title,
            body: None,
            urgency: Urgency::Normal,
            category: None,
            expire: Expire::Default,
            actions: Vec::new(),
            replaces: None,
            scope: None,
            question,
            remember: None,
        }
    }

    /// A message.
    #[must_use]
    pub fn tell(title: Message) -> Self {
        Self::base(title, false)
    }

    /// A question: the person must answer with one of the `actions`.
    ///
    /// # Errors
    /// `actions-invalid` when there is no action or an id stands twice.
    pub fn ask(title: Message, actions: Vec<Action>) -> Result<Self, Coded<NotificationCode>> {
        let mut n = Self::base(title, true);
        n.actions = actions;
        n.check_actions()?;
        Ok(n)
    }

    /// With a body.
    #[must_use]
    pub fn body(mut self, body: Message) -> Self {
        self.body = Some(body);
        self
    }

    /// With an urgency.
    #[must_use]
    pub fn urgency(mut self, urgency: Urgency) -> Self {
        self.urgency = urgency;
        self
    }

    /// With a category.
    #[must_use]
    pub fn category(mut self, category: Category) -> Self {
        self.category = Some(category);
        self
    }

    /// With an expiry.
    #[must_use]
    pub fn expire(mut self, expire: Expire) -> Self {
        self.expire = expire;
        self
    }

    /// Replacing an open notification.
    #[must_use]
    pub fn replaces(mut self, id: NoteId) -> Self {
        self.replaces = Some(id);
        self
    }

    /// Belonging to an occasion.
    #[must_use]
    pub fn scope(mut self, scope: Scope) -> Self {
        self.scope = Some(scope);
        self
    }

    /// The answer may be remembered as this setting (the box "remember"; only a question, only if the facade offers it; else the
    /// box is dropped when it is asked).
    #[must_use]
    pub fn remember(mut self, remember: Remember) -> Self {
        self.remember = Some(remember);
        self
    }

    /// What the answer may be remembered as, if the box is offered.
    #[must_use]
    pub fn remembering(&self) -> Option<&Remember> {
        self.remember.as_ref()
    }

    /// The same without the box "remember" (the facade drops it where nothing can draw it).
    #[must_use]
    pub fn without_remember(mut self) -> Self {
        self.remember = None;
        self
    }

    /// With a button (a message may have some too).
    ///
    /// # Errors
    /// `actions-invalid` when its id is already there.
    pub fn action(mut self, action: Action) -> Result<Self, Coded<NotificationCode>> {
        self.actions.push(action);
        self.check_actions()?;
        Ok(self)
    }

    /// Is it a question?
    #[must_use]
    pub fn is_question(&self) -> bool {
        self.question
    }

    /// The same with the values of its texts masked ([`crate::MASK`]): for a place the person does not own alone
    /// ([`crate::Form::System`]).
    #[must_use]
    pub fn redacted(&self) -> Self {
        let mut n = self.clone();
        n.title = n.title.redacted();
        n.body = n.body.as_ref().map(Message::redacted);
        for a in &mut n.actions {
            a.label = a.label.redacted();
        }
        n
    }

    /// The buttons fit: a question has one, no id stands twice. The fields are public, so the facade checks again when it shows.
    ///
    /// # Errors
    /// `actions-invalid` (`cause` = `no-action` or `duplicate-action`).
    pub fn check_actions(&self) -> Result<(), Coded<NotificationCode>> {
        let bad = |cause: &str| {
            Coded::new(NotificationCode::ActionsInvalid).with_text(keys::CAUSE, cause)
        };
        if self.question && self.actions.is_empty() {
            return Err(bad("no-action"));
        }
        for (i, a) in self.actions.iter().enumerate() {
            if self.actions[..i].iter().any(|b| b.id == a.id) {
                return Err(bad("duplicate-action"));
            }
        }
        Ok(())
    }
}
