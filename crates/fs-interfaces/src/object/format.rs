//! A format: ONE adapter between the bytes of a file format and our model.
//!
//! Pattern: Adapter in a Registry – bytes in, COMMANDS of a module out; a tree of our model in, bytes out. Nobody
//! converts format to format: every format speaks only with our model (a star, not a graph). Deviation: none.
//!
//! What a format can never do, by the shape of this trait:
//! - **write to a store** – it has none; reading gives [`Command`]s, and the module they are sent to applies its rules,
//!   its rights and its undo exactly as for typing by hand;
//! - **say who acts** – a [`Command`] has no sender; the receiving end of the link stamps it. A format is handed no
//!   `Context` at all;
//! - **reach a file or the network** – it is handed a reader and a writer, nothing else. It runs as its own process
//!   under the run profile `sealed` where the platform can seal; where it cannot, the answer to the person says so.
//!
//! The declaration ([`FormatSpec`], crate `fs-kernel-formats`) is what the package says it can do; this trait is the
//! doing. The rules that tie the two together are in [`run_format`] (cargo feature `conformance`).

use std::io::{Read, Write};

use fs_kernel_formats::{FormatSpec, KindKey};

use super::{Command, Keyed, Node};

/// The bounds the host sets for one reading. A format stops with [`FormatProblem::TooLarge`]; it never works past them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ReadLimits {
    /// At most this many bytes are taken from the reader.
    pub bytes: u64,
    /// At most this many commands come out.
    pub commands: usize,
}

impl ReadLimits {
    /// Limits for one reading.
    #[must_use]
    pub const fn new(bytes: u64, commands: usize) -> Self {
        Self { bytes, commands }
    }
}

/// Something of the file (or of the tree) that was left out, with the reason. Nothing is dropped silently: the person
/// sees the list before the commands are sent, and after an export.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct LeftOut {
    /// What it was, as far as it could be named (a part of the file, a field); empty when it had no name.
    pub what: String,
    /// Why it was left out, one line.
    pub reason: String,
}

impl LeftOut {
    /// One thing that was left out.
    #[must_use]
    pub fn new(what: &str, reason: &str) -> Self {
        Self {
            what: what.into(),
            reason: reason.into(),
        }
    }
}

/// What reading gave: the commands to send, in order, and what was left out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Reading {
    /// The commands, in the order they must be sent. All are for the kind that was asked.
    pub commands: Vec<Command>,
    /// What the format could not carry into our model.
    pub left_out: Vec<LeftOut>,
}

/// What writing gave, beside the bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Written {
    /// What of the tree the format could not carry.
    pub left_out: Vec<LeftOut>,
}

/// Why a format did not read or write.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FormatProblem {
    /// The package does not offer this: the direction or the kind is not in its declaration.
    NotOffered,
    /// The bytes are not this format.
    NotThisFormat,
    /// The bytes are this format, but broken; one line for the person.
    Broken(String),
    /// A bound of [`ReadLimits`] was reached.
    TooLarge,
    /// The reader or the writer failed.
    Io(String),
}

impl FormatProblem {
    /// The code for messages and reports.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::NotOffered => "format-not-offered",
            Self::NotThisFormat => "format-not-this-format",
            Self::Broken(_) => "format-broken",
            Self::TooLarge => "format-too-large",
            Self::Io(_) => "format-io",
        }
    }
}

/// Pattern: Adapter – one format ([`Keyed::key`] = its media type). A new format is a new object; no existing code
/// changes.
pub trait Format: Keyed + Send + Sync {
    /// What the package declares about this format. The same value the catalog carries.
    fn spec(&self) -> &FormatSpec;

    /// Reads a file into commands for the kind `into`.
    ///
    /// # Errors
    /// [`FormatProblem::NotOffered`] when the declaration does not read, or does not fill `into`;
    /// [`FormatProblem::NotThisFormat`] / [`FormatProblem::Broken`] for the bytes; [`FormatProblem::TooLarge`] at a
    /// bound. A single part that cannot be carried is no error: it goes into [`Reading::left_out`].
    fn read(
        &self,
        bytes: &mut dyn Read,
        into: &KindKey,
        limits: ReadLimits,
    ) -> Result<Reading, FormatProblem>;

    /// Writes a tree of our model as a file. Same tree in, same bytes out.
    ///
    /// # Errors
    /// [`FormatProblem::NotOffered`] when the declaration does not write, or the root of the tree is not a kind it
    /// writes from; [`FormatProblem::Io`] when the writer fails.
    fn write(&self, tree: &Node, out: &mut dyn Write) -> Result<Written, FormatProblem>;
}

/// What a run of [`run_format`] found.
#[cfg(feature = "conformance")]
#[derive(Debug, Default)]
pub struct FormatReport {
    /// Rules that failed.
    pub failures: Vec<String>,
    /// How many checks ran.
    pub checked: usize,
}

#[cfg(feature = "conformance")]
impl FormatReport {
    fn check(&mut self, holds: bool, rule: &str) {
        self.checked += 1;
        if !holds {
            self.failures.push(rule.to_owned());
        }
    }
}

/// The rules of every [`Format`], run by each format package against its own object. `sample` is a real file of the
/// format that gives at least one command for the first kind of the declaration; `garbage` is bytes that are not the
/// format.
///
/// Rules: the key is the media type of the declaration and the declaration has no fault; a kind that is not declared
/// is not offered (read); a format that does not write does not write, one that does not read does not read; every
/// command of a reading is for the kind that was asked; the same bytes give the same commands; with a bound of zero
/// commands the reading stops with `TooLarge` and with a bound of zero bytes nothing comes out; garbage is refused,
/// never read as something.
#[cfg(feature = "conformance")]
#[must_use]
pub fn run_format(format: &dyn Format, sample: &[u8], garbage: &[u8]) -> FormatReport {
    let mut report = FormatReport::default();
    let spec = format.spec();
    let wide = ReadLimits::new(u64::MAX, usize::MAX);
    report.check(
        format.key() == spec.media_type.as_str(),
        "the key is the media type of the declaration",
    );
    report.check(spec.faults().is_empty(), "the declaration has no fault");
    let undeclared = KindKey::new("conformance.not-a-kind");
    if let Some(undeclared) = &undeclared {
        report.check(
            format.read(&mut &*sample, undeclared, wide) == Err(FormatProblem::NotOffered),
            "a kind that is not declared is not offered",
        );
    }
    let mut sink = Vec::new();
    let any_tree = Node::new(spec.shapes.first().map_or("", KindKey::as_str), "");
    if !spec.writes {
        report.check(
            format.write(&any_tree, &mut sink) == Err(FormatProblem::NotOffered) && sink.is_empty(),
            "a format that does not write writes nothing",
        );
    }
    let Some(kind) = spec.shapes.first() else {
        return report;
    };
    if !spec.reads {
        report.check(
            format.read(&mut &*sample, kind, wide) == Err(FormatProblem::NotOffered),
            "a format that does not read reads nothing",
        );
        return report;
    }
    let first = format.read(&mut &*sample, kind, wide);
    report.check(
        first.as_ref().is_ok_and(|r| !r.commands.is_empty()),
        "the sample gives at least one command",
    );
    if let Ok(reading) = &first {
        report.check(
            reading.commands.iter().all(|c| c.kind == kind.as_str()),
            "every command is for the kind that was asked",
        );
        report.check(
            reading
                .commands
                .iter()
                .all(|c| c.trail == super::Trail::default()),
            "a format puts no command under a workflow",
        );
    }
    report.check(
        first == format.read(&mut &*sample, kind, wide),
        "the same bytes give the same commands",
    );
    report.check(
        format.read(&mut &*sample, kind, ReadLimits::new(u64::MAX, 0))
            == Err(FormatProblem::TooLarge),
        "with a bound of zero commands the reading stops as too large",
    );
    report.check(
        format
            .read(&mut &*sample, kind, ReadLimits::new(0, usize::MAX))
            .map_or(true, |r| r.commands.is_empty()),
        "with a bound of zero bytes no command comes out",
    );
    report.check(
        matches!(
            format.read(&mut &*garbage, kind, wide),
            Err(FormatProblem::NotThisFormat | FormatProblem::Broken(_))
        ),
        "garbage is refused, never read as something",
    );
    report
}
