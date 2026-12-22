//! Pattern: Value Object – why a byte transport refused; a closed set of words, no engine or toolkit error inside.
//!
//! The refusals of the byte halves.

use std::fmt;

use crate::{FrameError, TransportId};

/// Why a byte transport half refused. Small and closed: the text for a log is made from the word, never carried from a library.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ByteRefusal {
    /// The picture or the mapping is larger than the ceiling allows.
    TooLarge,
    /// The stride is smaller than one row, or the bytes do not fill `stride * height`.
    BadStride,
    /// The picture's format is not the one the buffers were made for.
    FormatMismatch,
    /// The picture's size is not the size the buffers were made for.
    SizeMismatch,
    /// The ticket lacks a field, has a field that does not fit, or carries no handle.
    BadTicket,
    /// No such buffer in the set.
    UnknownBuffer,
    /// The set was closed or never opened.
    Closed,
    /// This transport does not exist on this platform (the Null transport always answers so).
    NotHere,
}

impl ByteRefusal {
    /// The word as one fixed text.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::TooLarge => "too large",
            Self::BadStride => "bad stride",
            Self::FormatMismatch => "format mismatch",
            Self::SizeMismatch => "size mismatch",
            Self::BadTicket => "bad ticket",
            Self::UnknownBuffer => "unknown buffer",
            Self::Closed => "closed",
            Self::NotHere => "not available here",
        }
    }

    /// The same refusal as the error of the frame contract, for the transport that gave it.
    #[must_use]
    pub fn for_transport(self, transport: &TransportId) -> FrameError {
        FrameError::Unsupported {
            transport: transport.clone(),
            why: self.word().to_owned(),
        }
    }
}

impl fmt::Display for ByteRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for ByteRefusal {}
