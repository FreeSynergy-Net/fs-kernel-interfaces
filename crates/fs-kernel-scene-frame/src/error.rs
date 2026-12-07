//! Pattern: Value Object - every failure of the border is a value the host can show.
//!
//! What can go wrong at the border.

use std::fmt;

use crate::{BufferIndex, TransportId};

/// Errors of the frame border. Every one has a state the host can show; none is a panic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FrameError {
    /// Engine and host share no transport on this machine.
    NoCommonTransport,
    /// The transport exists but cannot serve this request; the text says why (for the log, not for the user).
    Unsupported { transport: TransportId, why: String },
    /// A call before `open` / `attach`.
    NotOpen,
    /// All buffers are still shown by the host.
    NoFreeBuffer,
    /// An index outside the swap set.
    UnknownBuffer(BufferIndex),
    /// The engine, its process or a GPU device is gone.
    Lost(String),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoCommonTransport => write!(f, "engine and host share no frame transport"),
            Self::Unsupported { transport, why } => write!(
                f,
                "frame transport {} cannot serve the request: {why}",
                transport.0
            ),
            Self::NotOpen => write!(f, "the frame stream is not open"),
            Self::NoFreeBuffer => write!(f, "no free frame buffer"),
            Self::UnknownBuffer(index) => {
                write!(f, "frame buffer {} is not in the swap set", index.0)
            }
            Self::Lost(what) => write!(f, "the frame stream is lost: {what}"),
        }
    }
}

impl std::error::Error for FrameError {}
