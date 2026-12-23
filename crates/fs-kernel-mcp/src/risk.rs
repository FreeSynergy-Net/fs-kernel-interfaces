//! Risk classes and where marks come from.
//!
//! Pattern: Strategy — [`RiskSource`] hides where marks are kept. Stage 1 reads them from mark files
//! ([`crate::MarkFiles`]); later they become annotations in the contracts, and only a new implementation
//! of this trait is needed, nothing in the generator changes. Trait: [`RiskSource`].

use crate::Target;

// Moved to the leaf crate `fs-kernel-risk` (0.7.2) and re-exported here: every old path keeps working.
pub use fs_kernel_risk::{Mark, RiskClass};

/// A written release for ONE tool: the words of a comment (`secret`, `key`, ...) that made the screen keep the tool
/// out are no secret here. It is visible (it is in the mark file) and revocable (delete the entry), and it lifts
/// comment-word hits only: a name that looks like a secret, an explicit `secret` annotation, a mark `excluded`
/// and the block list stay in force.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolRelease {
    /// Why the hit is a false alarm.
    pub reason: String,
    /// Where the false alarm sits, such as `common.capnp:122-124`.
    pub source: String,
    /// The places of the hit the release lifts, as the screen names them (`common/SupportReport.entries`): a release
    /// is for these hits only, a later hit at another place of the same tool is not released with them.
    pub paths: Vec<String>,
}

/// Pattern: Strategy - Where marks and releases come from.
pub trait RiskSource {
    /// The mark of a method or union member; `None` = no mark, which the generator treats as `unknown` and lists
    /// ([`RiskClass::of_mark`] is the one place that maps it). `None` is not `Some(Unknown)`. Never a default here.
    fn mark(&self, target: &Target) -> Option<Mark>;

    /// A written release of a field, parameter or method whose name looks like a secret but is not
    /// (for example a reaction key). Returns the reason. Without it the generator excludes the tool.
    fn release(&self, target: &Target) -> Option<String>;

    /// The specialist format of a free-format field ("jscontact", "markdown", ...), written down by a person:
    /// "a format, not a secret field". Without it the generator keeps the tool out.
    fn format(&self, target: &Target) -> Option<String>;

    /// The release of a tool for comment-word hits; `None` = none (the default: nobody released anything).
    fn tool_release(&self, _target: &Target) -> Option<ToolRelease> {
        None
    }

    /// Every target that carries a mark or release, to find marks that point at nothing.
    fn targets(&self) -> Vec<Target>;
}
