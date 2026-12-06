//! One way a picture travels from the engine to the host.

/// Name of a transport, e.g. `cpu-shared`, `vulkan-opaque-fd`, `linux-dmabuf`, `dxgi-shared-handle`, `metal-iosurface`,
/// `same-device`. A text and not an enum on purpose: a new way is a new object with a new name, no file here changes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TransportId(pub String);

impl TransportId {
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self(name.to_owned())
    }
}

/// How far a transport reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reach {
    /// Only when engine and host are linked into one process.
    SameProcess,
    /// Also between two processes on one machine (handles travel over the socket).
    SameMachine,
}

/// Pattern: Strategy – one exchangeable way a finished picture gets from the engine's memory into the host's.
///
/// Each way has two halves that live where their GPU types live: the exporting half in the engine adapter, the importing half in the
/// host adapter. Both halves implement this trait with the same [`TransportId`]; what they exchange is a [`crate::BufferTicket`].
/// The typed halves (`export` with the engine's texture type, `import` with the host's) are extension traits in those adapters,
/// never here.
pub trait FrameTransport {
    /// The name both halves agree on.
    fn id(&self) -> TransportId;

    /// Whether this way also works between two processes.
    fn reach(&self) -> Reach;

    /// Whether this way works on this machine right now (driver, extension, platform). Asked once before the negotiation.
    fn available(&self) -> bool;
}
