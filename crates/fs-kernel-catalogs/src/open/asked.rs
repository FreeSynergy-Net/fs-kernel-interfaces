//! The question: what was found out about a thing and what is wanted of it; the command and fact keys.
//!
//! Pattern: Parameter Object.

use fs_kernel_formats::Finding;

/// The command every access (menu, drop, CLI, MCP, REST) calls to ask. A read: it changes nothing and loads nothing.
pub const OPEN_ASK: &str = "open.ask";
/// The command that shows what nobody understands, raw. A read; see [`RawKind`].
pub const OPEN_RAW: &str = "open.raw";
/// The key of the fixed mark over every raw view ("not understood, shown raw"). A Form cannot hide it.
pub const RAW_MARK: &str = "open.raw.not-understood";

/// The fact key of [`Entry::holds`](crate::Entry::holds): the offer reads this media type.
pub const FACT_READS: &str = "format.reads";
/// The fact key of [`Entry::holds`](crate::Entry::holds): the offer DECLARES that it writes this media type. A
/// declaration, not the answer: whether this installation writes it (a closed format) is decided by [`answer`](super::answer).
pub const FACT_WRITES: &str = "format.writes";

/// What is wanted of the thing. Closed: the two directions a format declares, read in ONE place (`resolve.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Want {
    /// Read it into our model (open, import).
    Read,
    /// Write our model in it (save as, export).
    Write,
}

/// Pattern: Parameter Object - what the directory is asked.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Asked {
    /// What was found out about the thing (bytes beat the name, the name beats a claim).
    pub finding: Finding,
    /// What is wanted.
    pub want: Want,
}

impl Asked {
    /// A question.
    #[must_use]
    pub fn new(finding: Finding, want: Want) -> Self {
        Self { finding, want }
    }
}
