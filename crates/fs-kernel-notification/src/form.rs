//! The forms a notification is shown in, and what the host knows about the window.
//!
//! Pattern: Value objects (what the host tells the rule that chooses the forms, and the forms an outlet offers).

/// How a notification is shown (ADR 0106 point 4). The banner is no form of a notification: it shows a state of a view that stays.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Form {
    /// A short note in the window.
    Toast,
    /// A dialog that needs an answer.
    Modal,
    /// The notification of the operating system. Shown WITHOUT the parameters of the texts (the lock screen is not the person's alone).
    System,
}

impl Form {
    /// The name (`toast`, `modal`, `system`).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Toast => "toast",
            Self::Modal => "modal",
            Self::System => "system",
        }
    }
}

/// Where the program's window is, as far as the host knows.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Window {
    /// There is no window (a server, an updater).
    Absent,
    /// There is one, not in front or minimised.
    Away,
    /// In front.
    #[default]
    Front,
}

/// What the host tells the rule: the window and whether it is calm (no input in progress; ADR 0069 E5: a modal only in calm).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Situation {
    /// The window.
    pub window: Window,
    /// Nothing is being typed or dragged: a modal may take the screen.
    pub calm: bool,
}

impl Default for Situation {
    fn default() -> Self {
        Self {
            window: Window::Front,
            calm: true,
        }
    }
}
