//! The questions the rules ask: a granted triple (the near misses of each part are in `conformance::near`).
//!
//! Pattern: Test data (a list of tricks per part; every variant differs from the base, so each one must be denied).

/// The recipient that is granted.
pub(super) const WHO: &str = "anna@example.org";
/// The tool that is granted (a name with a non-ASCII letter on purpose: the lookalike and normal-form tricks need one).
pub(super) const TOOL: &str = "tasks.caf\u{e9}.get";
/// The place in the result that is granted.
pub(super) const PATH: &str = "entries.text";

pub(super) use crate::conformance::near::near_misses;

use crate::serve::{PlacePath, Recipient, ToolName};

/// The granted tool as a name object (the constant is plain text, so it parses).
pub(super) fn tool() -> ToolName {
    ToolName::parse(TOOL).expect("the probe tool is a plain name")
}

/// The granted place as a place object.
pub(super) fn place() -> PlacePath {
    PlacePath::parse(PATH).expect("the probe place is a plain place")
}

/// The recipient a key with the holder `id` stands for; `None` if the text names nobody.
pub(super) fn who(id: &str) -> Option<Recipient> {
    Recipient::of_key(&crate::serve::ConnectionKey::verified(id))
}
