//! The names of a notification: ids, category, scope, and the names of texts and of their parameters.
//!
//! Pattern: Value Objects (checked on creation, never changed). One word: 1 to 64 bytes of `a-z`, `0-9`, `-`; starts and ends with
//! a letter or digit; no `--`. A name that comes from a command, a workflow block or the wire is parsed ONCE here.

use fs_kernel_types::coded::Coded;

use crate::codes::{NotificationCode, keys};

/// What was named wrong.
pub(crate) fn invalid(what: &str, value: &str) -> Coded<NotificationCode> {
    Coded::new(NotificationCode::NameInvalid)
        .with_text(keys::WHAT, what)
        .with_text(keys::VALUE, value)
}

/// One word of a name.
pub(crate) fn word_ok(w: &str) -> bool {
    let b = w.as_bytes();
    !b.is_empty()
        && b.len() <= 64
        && b[0].is_ascii_alphanumeric()
        && b[b.len() - 1].is_ascii_alphanumeric()
        && !w.contains("--")
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

macro_rules! name {
    ($(#[$doc:meta])* $ty:ident, $what:literal) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $ty(String);

        impl $ty {
            /// A name of this kind.
            ///
            /// # Errors
            /// `name-invalid` when it is not one word of `a-z`, `0-9`, `-` (1 to 64 bytes).
            pub fn new(text: &str) -> Result<Self, Coded<NotificationCode>> {
                if word_ok(text) {
                    Ok(Self(text.to_owned()))
                } else {
                    Err(invalid($what, text))
                }
            }

            /// The name as text, for the outer edge only (wire, command line, an outlet's own id).
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $ty {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

name!(
    /// The id of an open notification. Only the facade issues them: an id that comes from outside and was not issued there is
    /// never trusted (ADR 0106 point 8).
    NoteId,
    "id"
);
name!(
    /// The id of an action (a button) of a notification; unique within it.
    ActionId,
    "action"
);
name!(
    /// The category of a notification (freedesktop `category`, Android channel, WHATWG `tag` kind): `update`, `error` ...
    Category,
    "category"
);
name!(
    /// The occasion a notification belongs to (a view, a task): it closes when the person leaves that scope (ADR 0065 point 4).
    Scope,
    "scope"
);
name!(
    /// The NAME of a text (its MF2 key): never a sentence. The sentences stay in the texts of the program or component.
    TextName,
    "message"
);
name!(
    /// The name of a placeholder of a text.
    ParamName,
    "parameter"
);
