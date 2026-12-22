//! A format: ONE adapter between the bytes of a file format and our model.
//!
//! Pattern: Adapter in a Registry – bytes in, the THINGS TO MAKE out ([`Made`]); a tree of our model in, bytes out. Nobody
//! converts format to format: every format speaks only with our model (a star, not a graph). Deviation: none.
//!
//! What a format can never do, by the shape of this trait:
//! - **write to a store** – it has none; reading gives a list of things to make, the receiving end turns each into a
//!   command of the module, and the module applies its rules, its rights and its undo exactly as for typing by hand;
//! - **touch what is already there** – a [`Made`] has no field for an existing record. The output of a format is the
//!   attack surface (the commands run with the rights of the person who clicked Import), so it can only ADD: new
//!   records, and things added to records of the same reading. Words that take away or change membership are refused
//!   whatever a module declares ([`Reading::checked`]);
//! - **say who acts** – it is handed no `Context`; the receiving end stamps the commands it builds;
//! - **reach a file or the network, or work past a bound** – it is handed a reader that ends at the bound and a
//!   bounded writer ([`BoundedWriter`]), nothing else. It runs as its own process
//!   under the run profile `sealed` where the platform can seal; where it cannot, the answer to the person says so.
//!
//! The declaration ([`FormatSpec`], crate `fs-kernel-formats`) is what the package says it can do; this trait is the
//! doing. The rules that tie the two together are in [`run_format`] (cargo feature `conformance`).

use std::io::{Read, Write};

use fs_kernel_formats::{FeatureName, FormatSpec, KindKey};

use super::{Keyed, LeftOut, Node, ReadLimits, Reading};

/// What writing gave, beside the bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Written {
    /// What of the tree the format could not carry.
    pub left_out: Vec<LeftOut>,
}

/// Pattern: Decorator – a writer that takes at most `limit` bytes and then fails. The host wraps the writer it hands to
/// [`Format::write`] in it, so the bound of an export holds by construction, not by the format's good will.
#[derive(Debug)]
pub struct BoundedWriter<W> {
    inner: W,
    left: u64,
}

impl<W: Write> BoundedWriter<W> {
    /// `inner`, taking at most `limit` bytes.
    pub fn new(inner: W, limit: u64) -> Self {
        Self { inner, left: limit }
    }

    /// The writer back.
    pub fn into_inner(self) -> W {
        self.inner
    }
}

impl<W: Write> Write for BoundedWriter<W> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let wanted = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        if wanted > self.left {
            return Err(std::io::Error::new(
                std::io::ErrorKind::FileTooLarge,
                "the bound of this export is reached",
            ));
        }
        let taken = self.inner.write(bytes)?;
        self.left -= u64::try_from(taken).unwrap_or(u64::MAX).min(self.left);
        Ok(taken)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

/// Pattern: Value Object - what a conversion of content measured: sizes and the features the file required.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct MeasuredFacts {
    /// Bytes read.
    pub bytes_in: u64,
    /// Bytes written.
    pub bytes_out: u64,
    /// The features the file required (for glTF: `extensionsRequired`), as the format measured them.
    pub features: Vec<FeatureName>,
}

impl MeasuredFacts {
    /// The facts of a conversion.
    #[must_use]
    pub fn new(bytes_in: u64, bytes_out: u64, features: Vec<FeatureName>) -> Self {
        Self {
            bytes_in,
            bytes_out,
            features,
        }
    }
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

    /// Reads a file into the things to make for the kind `into`.
    ///
    /// # Errors
    /// [`FormatProblem::NotOffered`] when the declaration does not read, or does not fill `into`;
    /// [`FormatProblem::NotThisFormat`] / [`FormatProblem::Broken`] for the bytes; [`FormatProblem::TooLarge`] at a
    /// bound. A single part that cannot be carried is no error: it goes into [`Reading::left_out`]. The result is
    /// only a proposal: no command comes out of it before it is checked ([`Reading::checked`]).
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

    /// Streams the content of a file in and the canonical form of its kind out (for a model: a Draco glTF in, plain glTF
    /// out), bounded and sealed: it is handed no store, no context and no path. The host wraps `out` in a
    /// [`BoundedWriter`] and stores what comes out behind a file reference; the object carries the reference and the
    /// measured facts, never the bytes. Call it through [`convert_checked`], which keeps the rule about features.
    ///
    /// Default: not offered. A new method with a default is additive (a format written before it keeps compiling).
    ///
    /// # Errors
    /// [`FormatProblem::NotOffered`] (the default); [`FormatProblem::NotThisFormat`] / [`FormatProblem::Broken`] for the
    /// bytes; [`FormatProblem::TooLarge`] at a bound; [`FormatProblem::Io`] when the reader or the writer fails.
    fn convert_content(
        &self,
        src: &mut dyn Read,
        out: &mut dyn Write,
        limits: ReadLimits,
    ) -> Result<MeasuredFacts, FormatProblem> {
        let _ = (src, out, limits);
        Err(FormatProblem::NotOffered)
    }
}

/// Pattern: Guard - the rule the host keeps around [`Format::convert_content`]: a package converts only what its declaration
/// says it can. `needed` are the features the file requires, measured by the host (beside the sniffer); a package that
/// does not read, or that does not list every one of them, is refused as `NotOffered` and nothing is read from `src`.
///
/// # Errors
/// [`FormatProblem::NotOffered`] as said, else what [`Format::convert_content`] gives.
pub fn convert_checked(
    format: &dyn Format,
    needed: &[FeatureName],
    src: &mut dyn Read,
    out: &mut dyn Write,
    limits: ReadLimits,
) -> Result<MeasuredFacts, FormatProblem> {
    let spec = format.spec();
    if !spec.reads || !spec.covers_features(needed) {
        return Err(FormatProblem::NotOffered);
    }
    format.convert_content(src, out, limits)
}
