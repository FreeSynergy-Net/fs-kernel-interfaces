//! Pattern: Port (ports and adapters) – a trust object ASKS for the files that prove a catalog file, one by one and
//! by name; the delivery of the source answers. The object holds no network and no path: it only knows names.
//!
//! Why asking instead of handing in: a signature is one file, but a TUF proof is a chain whose length nobody knows
//! before it is walked (`2.root.json`, `3.root.json` ... until one is missing, then `timestamp.json`, a snapshot, the
//! targets). Only the object knows the next name; only the delivery knows where a name lives.
//!
//! Every answer is bytes nobody has vouched for. The names an object asks for may come out of such bytes too, so a
//! name is a checked [`FileName`] (no path, no parent) and every question carries its own size limit.

use std::fmt;

/// The longest [`FileName`], in bytes.
const MAX_NAME: usize = 255;

/// The name of ONE file in a source: `catalog.xml`, `catalog.xml.asc`, `timestamp.json`, `3.root.json`.
/// Never a path. Not a text for people, so not an `fs-kernel-types` text: its alphabet is closed (ASCII lower-case letters,
/// digits, `.`, `_`, `-`), it begins with a letter or a digit, does not end with `.` and is at most 255 bytes long.
/// A name outside these rules (a TUF role whose name needs encoding) cannot be asked for; the object then refuses
/// the file.
///
/// The rules make a name ONE plain file on every system we run on: lower case only, because Windows and macOS fold
/// case (`Catalog.XML` and `catalog.xml` would be one file there); no dot at the end, because Windows drops it; and
/// none of the Windows device names (`con`, `prn`, `aux`, `nul`, `com1`-`com9`, `lpt1`-`lpt9`), with or without an
/// ending (`nul.json`), because opening one opens a device and not a file of the source.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileName(String);

/// Why a text is not a [`FileName`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NameRefusal {
    /// Nothing was given.
    Empty,
    /// More than 255 bytes.
    TooLong,
    /// The first character is not an ASCII lower-case letter or digit (this also stops `.`, `..` and hidden files).
    Start,
    /// A character outside ASCII lower-case letters, digits, `.`, `_`, `-` (this also stops every separator and
    /// every upper-case letter).
    Character,
    /// The name ends with `.`.
    End,
    /// The part before the first `.` is a Windows device name.
    Device,
}

impl FileName {
    /// Checks `name` against the rules of the type.
    ///
    /// # Errors
    /// [`NameRefusal`]: the first rule that does not hold.
    pub fn parse(name: &str) -> Result<Self, NameRefusal> {
        let first = name.bytes().next().ok_or(NameRefusal::Empty)?;
        if name.len() > MAX_NAME {
            return Err(NameRefusal::TooLong);
        }
        let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
        if !plain(first) {
            return Err(NameRefusal::Start);
        }
        if !name
            .bytes()
            .all(|b| plain(b) || matches!(b, b'.' | b'_' | b'-'))
        {
            return Err(NameRefusal::Character);
        }
        if name.ends_with('.') {
            return Err(NameRefusal::End);
        }
        if is_device(name.split('.').next().unwrap_or(name)) {
            return Err(NameRefusal::Device);
        }
        Ok(Self(name.to_owned()))
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// True for a Windows device name; `stem` is lower case already.
fn is_device(stem: &str) -> bool {
    let numbered = |prefix: &str| {
        stem.strip_prefix(prefix)
            .is_some_and(|n| matches!(n.as_bytes(), [b'1'..=b'9']))
    };
    matches!(stem, "con" | "prn" | "aux" | "nul") || numbered("com") || numbered("lpt")
}

impl fmt::Display for FileName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Why a question for a proof file got no answer. "The source has no such file" is NOT a fault (it is `Ok(None)`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProofFault {
    /// The file is there but larger than the limit of the question. Nothing of it is handed over.
    TooLarge,
    /// The file could not be read; first error line.
    Failed(String),
}

/// Pattern: Port - What a source delivered beside its catalog file, asked for by name. One object per fetch of one source; the
/// module that fetches hands it to each trust object in [`Fetched::proofs`](crate::Fetched::proofs).
///
/// Duties of an implementation:
/// - it answers only from what belongs to this source and this fetch – a name never leaves that place (the
///   [`FileName`] rules stop a path; a link that points out of the place is refused as [`ProofFault::Failed`]);
/// - it never reads more than `limit + 1` bytes of a file;
/// - it has a total budget for one fetch (how many answers, how many bytes) and answers [`ProofFault::Failed`] when
///   it is used up: an object with a mistake in its chain walk cannot make it read without end;
/// - a name is matched as written, byte for byte, never by a folding file system;
/// - the same name asked twice within one fetch gives the same bytes (a chain is checked against ONE state);
/// - it believes nothing and checks nothing: that is the asking object's work.
pub trait Proofs: fmt::Debug {
    /// The bytes of the file `name`, when they are at most `limit` bytes.
    ///
    /// `Ok(None)`: the source has no file of this name. An object that walks a chain reads this as "the chain ends
    /// here"; an object that needs the file refuses with [`TrustRefusal::Unsigned`](crate::TrustRefusal::Unsigned).
    ///
    /// # Errors
    /// [`ProofFault`]: the file is larger than `limit`, or reading failed. Neither is ever read as "no such file":
    /// the asking object refuses with [`TrustRefusal::Failed`](crate::TrustRefusal::Failed).
    fn proof(&self, name: &FileName, limit: usize) -> Result<Option<Vec<u8>>, ProofFault>;
}

/// A source that delivered nothing beside its file: every question is answered with `Ok(None)`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NoProofs;

impl Proofs for NoProofs {
    fn proof(&self, _: &FileName, _: usize) -> Result<Option<Vec<u8>>, ProofFault> {
        Ok(None)
    }
}
