//! Pattern: Strategy (in a Registry) – the halves of a transport that MOVES BYTES.
//!
//! Transports that share GPU memory keep their typed halves in the adapters, where their GPU types live (see
//! [`crate::FrameTransport`]). A transport that moves bytes (shared memory today, a socket or a browser message later) needs no
//! GPU type, so its halves can stand here and every engine and host can use any of them without naming one.

use super::{ByteRefusal, FramePicture};
use crate::{BufferIndex, BufferTicket, FrameSpec, FrameTransport, SwapSet, TransportId};

/// The exporting half of a byte transport: allocates the buffers of a stream. The engine side (attach, warm-up, draw, read back)
/// stays in the engine adapter and only hands finished pictures to the [`ByteSink`].
pub trait ByteExport: FrameTransport {
    /// Allocate `buffers` buffers for pictures of `spec`. The tickets are in buffer order and carry what the importing half needs.
    ///
    /// # Errors
    /// [`ByteRefusal::TooLarge`] above the ceiling of the transport, [`ByteRefusal::NotHere`] where it cannot work.
    fn allocate(
        &self,
        spec: &FrameSpec,
        buffers: usize,
    ) -> Result<(Vec<BufferTicket>, Box<dyn ByteSink>), ByteRefusal>;
}

/// The open buffers of the exporting half.
pub trait ByteSink: Send {
    /// Put a finished picture into `buffer`.
    ///
    /// # Errors
    /// [`ByteRefusal::UnknownBuffer`], [`ByteRefusal::SizeMismatch`], [`ByteRefusal::FormatMismatch`] (not what the buffers were made
    /// for), [`ByteRefusal::Closed`].
    fn put(&mut self, buffer: BufferIndex, picture: &FramePicture) -> Result<(), ByteRefusal>;
}

/// The importing half of a byte transport: takes the buffers of a stream over. The other process is untrusted: a ticket or a
/// buffer whose declared size, stride or format does not fit what was mapped is refused before one byte is read.
pub trait ByteImport: FrameTransport {
    /// Take over every ticket (and with it every handle: they close when the result is dropped, or on an error).
    ///
    /// # Errors
    /// [`ByteRefusal::BadTicket`], [`ByteRefusal::TooLarge`] above the ceiling, [`ByteRefusal::NotHere`].
    fn open(&self, set: SwapSet) -> Result<Box<dyn ByteSource>, ByteRefusal>;
}

/// The open buffers of the importing half.
pub trait ByteSource: Send {
    /// How many buffers there are.
    fn buffers(&self) -> usize;

    /// The picture in `buffer`; only to be asked while the buffer belongs to the host.
    ///
    /// # Errors
    /// [`ByteRefusal::UnknownBuffer`], [`ByteRefusal::Closed`].
    fn read(&self, buffer: BufferIndex) -> Result<FramePicture, ByteRefusal>;
}

/// Pattern: Null Object – the transport on a platform that has none (wasm, a sandbox): offers nothing and refuses both halves, so
/// the contract compiles and the negotiation falls through to another way.
#[derive(Clone, Debug)]
pub struct NullBytes(TransportId);

impl NullBytes {
    /// A Null transport that stands in for the transport `id`.
    #[must_use]
    pub fn standing_in(id: TransportId) -> Self {
        Self(id)
    }

    /// A Null transport that stands in for the transport called `name`. Old shape: `standing_in(TransportId)` is the one to use; this one is deleted at the 0.9.0 breaking release (no new deprecation mark here: its callers are in this workspace, they are changed in that release).
    #[must_use]
    pub fn standing_in_for(name: &str) -> Self {
        Self::standing_in(TransportId::new(name))
    }
}

impl fs_kernel_registry::Keyed for NullBytes {
    fn key(&self) -> &str {
        &self.0.0
    }
}

impl FrameTransport for NullBytes {
    fn offer(&self) -> Option<crate::TransportOffer> {
        None
    }
}

impl ByteExport for NullBytes {
    fn allocate(
        &self,
        _spec: &FrameSpec,
        _buffers: usize,
    ) -> Result<(Vec<BufferTicket>, Box<dyn ByteSink>), ByteRefusal> {
        Err(ByteRefusal::NotHere)
    }
}

impl ByteImport for NullBytes {
    fn open(&self, _set: SwapSet) -> Result<Box<dyn ByteSource>, ByteRefusal> {
        Err(ByteRefusal::NotHere)
    }
}
