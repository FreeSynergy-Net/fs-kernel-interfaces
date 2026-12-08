//! Pattern: Value Object - the answer to `package.state`: what the system has under one package name. It has three
//! values because "I could not find out" is not "it is not there".

use crate::module::Applied;

/// The command key that asks it (record = the package name, no argument; changes nothing).
pub const PACKAGE_STATE: &str = "package.state";

const ABSENT: &str = "absent";
const PRESENT: &str = "present ";
const UNKNOWN: &str = "unknown";

/// Pattern: Value Object - the version the system names, as its publisher wrote it. Compared, never ordered here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemVersion(String);

impl SystemVersion {
    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Pattern: Value Object - what is there under a package name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Presence {
    /// The system was asked and has nothing under the name. Only this allows a first install.
    Absent,
    /// Installed, in exactly one version the system can name.
    Present(SystemVersion),
    /// Not found out: the system cannot be asked, its answer cannot be read, or it has several versions.
    Unknown,
}

impl Presence {
    /// Installed in `version`; a text that is empty, longer than 128 bytes or holds a space or a control character is
    /// [`Presence::Unknown`].
    #[must_use]
    pub fn present(version: &str) -> Self {
        let fits = (1..=128).contains(&version.len())
            && !version.chars().any(|c| c.is_whitespace() || c.is_control());
        if fits {
            Self::Present(SystemVersion(version.to_owned()))
        } else {
            Self::Unknown
        }
    }

    /// The text of the reply, written by a backend.
    #[must_use]
    pub fn reply(&self) -> String {
        match self {
            Self::Absent => ABSENT.to_owned(),
            Self::Present(version) => format!("{PRESENT}{}", version.0),
            Self::Unknown => UNKNOWN.to_owned(),
        }
    }

    /// Read from the reply of a backend. Every text but the two exact forms is [`Presence::Unknown`].
    #[must_use]
    pub fn answered(reply: &Applied) -> Self {
        match reply.text.as_str() {
            ABSENT => Self::Absent,
            text => text
                .strip_prefix(PRESENT)
                .map_or(Self::Unknown, Self::present),
        }
    }
}
