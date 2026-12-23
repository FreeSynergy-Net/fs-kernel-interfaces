//! A text of a notification: the name of an MF2 text and typed parameters.
//!
//! Pattern: Value object (checked on creation, never changed). The program does not write a sentence; it names the text and the
//! parameters ([`Message`]), the frontend words it. A [`Message`] is the dynamic form of `fs_kernel_types::coded::Code` (whose
//! prefix is a static string and so cannot come from a command or a workflow block).

use fs_kernel_types::coded::{Code, Coded, Param};

use crate::codes::NotificationCode;
use crate::names::{ParamName, TextName};

/// What stands in the place of a value that must not be shown.
pub const MASK: &str = "…";

/// A text of a notification: the name of its MF2 text and typed parameters, never a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    key: TextName,
    params: Vec<(ParamName, Param)>,
}

impl Message {
    /// The text with this name and no parameters.
    #[must_use]
    pub fn new(key: TextName) -> Self {
        Self {
            key,
            params: Vec::new(),
        }
    }

    /// A text parameter.
    #[must_use]
    pub fn with_text(self, name: ParamName, value: impl Into<String>) -> Self {
        self.with_param(name, Param::Text(value.into()))
    }

    /// A number parameter.
    ///
    /// Shown unmasked: a number appears openly on the system form and on the lock screen (only texts are masked). A secret number (a
    /// one-time code, an amount) must go as text ([`Message::with_text`]).
    #[must_use]
    pub fn with_number(self, name: ParamName, value: u64) -> Self {
        self.with_param(name, Param::Number(value))
    }

    fn with_param(mut self, name: ParamName, value: Param) -> Self {
        self.params.push((name, value));
        self
    }

    /// The message of a code of any crate (its message key and parameters, unchanged).
    ///
    /// # Errors
    /// `name-invalid` when the key or a parameter key of the code is not a word (a code of another crate that breaks the form).
    pub fn from_code(code: &Code) -> Result<Self, Coded<NotificationCode>> {
        let mut m = Self::new(TextName::new(&code.message_key())?);
        for (k, v) in &code.params {
            m = m.with_param(ParamName::new(k)?, v.clone());
        }
        Ok(m)
    }

    /// The name of the MF2 text.
    #[must_use]
    pub fn key(&self) -> &TextName {
        &self.key
    }

    /// The parameters, in order.
    pub fn params(&self) -> impl Iterator<Item = (&ParamName, &Param)> {
        self.params.iter().map(|(k, v)| (k, v))
    }

    /// The same text with every text VALUE masked ([`MASK`]; a number stays a number) and every name kept: what may be shown where
    /// the screen is not the person's alone (the lock screen, the system form; ADR 0106 point 8, ADR 0069 E2). The names stay so the
    /// MF2 text still finds every placeholder and says a sentence; with no parameter at all it would not resolve.
    #[must_use]
    pub fn redacted(&self) -> Self {
        Self {
            key: self.key.clone(),
            params: self
                .params
                .iter()
                .map(|(name, value)| {
                    let kept = match value {
                        // A number stays a number: `.input {$count :number}` takes no text (mf2-runtime: BadOperand), the
                        // plural form needs it, and a count names no person.
                        Param::Number(n) => Param::Number(*n),
                        _ => Param::Text(MASK.to_owned()),
                    };
                    (name.clone(), kept)
                })
                .collect(),
        }
    }
}
