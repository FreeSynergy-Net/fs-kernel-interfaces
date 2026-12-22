//! The channels `pinned`, `pinned-order` and `pinned-label` of `rows@1.2.0`: a row the module marks as pinned (the generic "My Card" list).
//!
//! Pattern: Value Object under a Layer Supertype (`fs_kernel_types::contract_name::CheckedName`) - the label is checked once, an object name from there on.
//! The label is the NAME of a text object (`fs_kernel_types::ObjectName`, e.g. `mycard.you`), never the words: the frontend shows the object in the
//! language of the viewer.

use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{ObjectName, TypeProblem};

/// The name of the channel that says a row is pinned (a flag).
pub const PINNED_CHANNEL: &str = "pinned";

/// The name of the channel that holds the place among the pinned rows (a number).
pub const PINNED_ORDER_CHANNEL: &str = "pinned-order";

/// The name of the channel that holds the label of a pinned row (the name of a text object).
pub const PINNED_LABEL_CHANNEL: &str = "pinned-label";

/// Pattern: Value Object - the value of `pinned-label`: the name of a text object (`mycard.you`), 2 to 8 dot-separated segments, as an
/// [`ObjectName`]. For DISPLAY ONLY: it grants no right. A raw word such as `You` is refused (no dot, upper case).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PinnedLabel(ObjectName);

impl PinnedLabel {
    /// The text object this label names.
    #[must_use]
    pub fn object(&self) -> &ObjectName {
        &self.0
    }
}

impl CheckedName for PinnedLabel {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        ObjectName::parse(text).map(Self).map_err(TypeProblem::from)
    }

    fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl std::fmt::Display for PinnedLabel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
