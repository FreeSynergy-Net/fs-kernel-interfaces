//! How the host finds the buffers the engine draws into.

use crate::{FrameSpec, TransportId};

/// A raw operating system handle: a file descriptor on Unix, a `HANDLE` on Windows, a Mach port on Apple systems.
///
/// Ownership moves with the ticket: who receives a ticket closes its handles. A socket proxy passes them the way the system
/// demands (`SCM_RIGHTS`, `DuplicateHandle`, a Mach message); inside one process the number is used as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RawOsHandle(pub i64);

/// One buffer of the swap set, described so that the importing half of the transport can open it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BufferTicket {
    /// Meaning fixed by the transport (e.g. memory size and type index, stride, modifier, name of a shared memory block).
    /// Plain bytes so the ticket can cross a socket unchanged.
    pub payload: Vec<u8>,
    /// Operating system handles that belong to the buffer; may be empty.
    pub handles: Vec<RawOsHandle>,
}

/// The buffers of one opened picture stream: the engine draws into them in turn, the host reads the one that is ready.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwapSet {
    /// The transport both sides agreed on.
    pub transport: TransportId,
    /// What was really allocated (the engine may answer with another format or size than asked; the host must read this).
    pub spec: FrameSpec,
    /// Two or three buffers; the position is the [`crate::BufferIndex`].
    pub buffers: Vec<BufferTicket>,
}
