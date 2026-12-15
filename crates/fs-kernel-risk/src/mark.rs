//! `Mark`: what a source says about one target.
//!
//! Pattern: Value Object - the class plus the facts a mark file carries.

use crate::RiskClass;

/// What a source says about one target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// Risk class.
    pub class: RiskClass,
    /// Capability id the contract knows, such as `message.send`; used as the tool name.
    pub capability: Option<String>,
    /// Offered as a resource (a file or a feed), not as a tool.
    pub resource: bool,
    /// Why, for exclusions.
    pub reason: Option<String>,
}
