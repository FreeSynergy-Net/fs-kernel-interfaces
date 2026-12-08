//! Pattern: Data Transfer Object - what crosses the border to find a buffer; deviation: not `Clone`, because it owns operating system handles.
//!
//! How the host finds the buffers the engine draws into.

use crate::{FrameSpec, TransportId};

/// A raw operating system handle: a file descriptor on Unix, a `HANDLE` on Windows, a Mach port on Apple systems.
///
/// Ownership moves with the ticket: who receives a ticket closes its handles. A socket proxy passes them the way the system
/// demands (`SCM_RIGHTS`, `DuplicateHandle`, a Mach message); inside one process the number is used as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RawOsHandle(pub i64);

/// One named number of a ticket (e.g. `stride`, `size`, `memory-type`, `modifier`). The names belong to the transport.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TicketField {
    pub name: String,
    pub value: u64,
}

/// One buffer of the swap set, described so that the importing half of the transport can open it.
///
/// Size and pixel format are NOT repeated here: they stand once in [`SwapSet::spec`]. Named numbers instead of packed bytes, so
/// the two halves (two repositories) need no shared code and a ticket crosses a socket unchanged.
///
/// Not `Clone` on purpose: a ticket owns its handles, and a handle that was imported once belongs to the graphics driver.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct BufferTicket {
    pub fields: Vec<TicketField>,
    /// Operating system handles that belong to the buffer; may be empty.
    pub handles: Vec<RawOsHandle>,
}

impl BufferTicket {
    /// Add a named number.
    #[must_use]
    pub fn with(mut self, name: &str, value: u64) -> Self {
        self.fields.push(TicketField {
            name: name.to_owned(),
            value,
        });
        self
    }

    /// The number called `name`, if the ticket has it.
    #[must_use]
    pub fn field(&self, name: &str) -> Option<u64> {
        self.fields.iter().find(|f| f.name == name).map(|f| f.value)
    }
}

/// The buffers of one opened picture stream: the engine draws into them in turn, the host reads the one that is ready.
///
/// Who may touch a buffer: the engine, until it names the buffer in a [`crate::FrameReady`]; from then the host, until the host
/// gives it back ([`crate::FrameSink::show`] returns it, the caller passes it to [`crate::FrameSource::release`]). Never both.
/// Not `Clone`: it is handed over once, from the source to the sink.
#[derive(Debug, PartialEq, Eq)]
pub struct SwapSet {
    /// The transport both sides agreed on.
    pub transport: TransportId,
    /// What was really allocated (the engine may answer with another format, or a size not larger than asked; the host must read this).
    pub spec: FrameSpec,
    /// Two or three buffers; the position is the [`crate::BufferIndex`].
    pub buffers: Vec<BufferTicket>,
}
