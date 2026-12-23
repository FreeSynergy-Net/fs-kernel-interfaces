//! `fs-kernel-notification`: the notification standard. What a program says to the person (a message, a failure, a question) is
//! ONE set of value objects; where and how it appears (a toast, a dialog, the notification of the operating system) is decided by
//! a rule that is a setting and shown by an [`Outlet`] that a frontend or an adapter brings. This crate has neither a window, nor
//! an operating system, nor settings.
//!
//! The core is the common ground of freedesktop Notifications 1.3, the XDG portal, Windows App Notifications, Android and WHATWG
//! Notifications: id and `replaces`, urgency low/normal/critical, title and body as NAMES of texts with parameters (ADR 0057: the
//! program words them in MF2), actions, expiry, category, close reason expired/dismissed/closed/undefined.
//!
//! * Objects: [`Message`], [`Notification`], [`Action`], [`Urgency`], [`Expire`], [`CloseReason`], the names ([`NoteId`],
//!   [`ActionId`], [`Category`], [`Scope`], [`TextName`], [`ParamName`]) and the box "remember" ([`Remember`], [`Offer`]).
//! * The port: [`Outlet`] with [`Form`], [`Window`], [`Situation`].
//! * What happens: [`Event`], [`Observer`], [`Open`], [`Outcome`].
//! * The commands: [`NotificationCommand`] (keys as `CommandKey`); the names of the texts of the notices: [`NoticeText`].
//! * Feature `conformance`: the rows every outlet must pass and a fake outlet.
//!
//! Deliberately not here: the facade that issues ids and checks answers, the rule that chooses a form, remembering over settings.
//! The system form never gets the values of the texts: text values are masked, the names stay ([`MASK`]; see [`Message::redacted`]).
//!
//! Pattern: Port and Adapter ([`Outlet`]) + Value Objects + Observer (the shape of [`Event`]). Deviation: none.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod close_reason;
mod codes;
mod command;
mod events;
mod form;
mod message;
mod names;
mod notification;
mod offer;
mod open;
mod outlet;
mod remember;
mod texts;
mod urgency;

#[cfg(feature = "conformance")]
pub mod conformance;

pub use close_reason::CloseReason;
pub use codes::{NotificationCode, keys};
pub use command::NotificationCommand;
pub use events::{Event, Observer};
pub use form::{Form, Situation, Window};
pub use message::{MASK, Message};
pub use names::{ActionId, Category, NoteId, ParamName, Scope, TextName};
pub use notification::{Action, Notification};
pub use offer::Offer;
pub use open::{Open, Outcome};
pub use outlet::Outlet;
pub use remember::{Remember, RememberKey, RememberTarget};
pub use texts::{NoticeText, settings_action};
pub use urgency::{Expire, Urgency};
