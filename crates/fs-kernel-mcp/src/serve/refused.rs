//! Why a call was not started.
//!
//! Pattern: Value object (a closed set of reasons, each one something the caller must tell apart: a typed refusal, never
//! `None`). The set is closed on purpose: a new reason is a new variant and breaks every `match` on it.

use std::fmt;

/// Why [`super::Calls::call`] did not start a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The tool is not one this program declares: no command belongs to it (a name or words that do not belong together
    /// with the table of the program).
    Undeclared,
    /// The entry of the tool cannot name a command at all (it has no command words).
    Malformed,
    /// The connection has no verified key, so nobody stands behind the call.
    NoKey,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Undeclared => "this tool has no command in this program",
            Self::Malformed => "this tool names no command",
            Self::NoKey => "this connection has no verified key",
        })
    }
}
