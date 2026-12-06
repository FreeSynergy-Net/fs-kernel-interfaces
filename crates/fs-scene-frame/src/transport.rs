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

/// Which GPU AND driver a side works on, as bytes both halves of ONE transport compute the same way (Vulkan: `deviceUUID` followed
/// by `driverUUID`, 32 bytes - the Vulkan rule for sharing opaque memory needs both equal; DX12: the adapter LUID; Metal: the
/// registry id). Only compared for equality, never read.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DeviceKey(pub Vec<u8>);

/// "I can do this transport here, on this device." What each side puts on the table for the negotiation.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TransportOffer {
    pub id: TransportId,
    /// `None`: the way does not depend on the GPU (bytes in memory). `Some`: both sides must sit on the SAME device, otherwise GPU
    /// memory cannot be shared; a laptop with two GPUs is the case this catches before anything is allocated.
    pub device: Option<DeviceKey>,
}

impl TransportOffer {
    /// An offer that does not depend on the GPU.
    #[must_use]
    pub fn anywhere(name: &str) -> Self {
        Self { id: TransportId::new(name), device: None }
    }

    /// An offer bound to one GPU.
    #[must_use]
    pub fn on_device(name: &str, device: DeviceKey) -> Self {
        Self { id: TransportId::new(name), device: Some(device) }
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
/// host adapter. Both halves implement this trait with the same [`TransportId`]; what they exchange is a [`crate::BufferTicket`]
/// whose field names are fixed in the documentation of the transport (one place both halves cite). The typed halves (`export`
/// with the engine's texture type, `import` with the host's and the agreed [`crate::FrameSpec`]) are extension traits in those
/// adapters, never here.
///
/// A way that shares GPU memory relies on driver behaviour. Such a transport offers itself only on drivers it was proven on (a list
/// kept as data next to the object); everywhere else it returns `None` and the negotiation falls back to the next way.
pub trait FrameTransport {
    /// The name both halves agree on.
    fn id(&self) -> TransportId;

    /// Whether this way also works between two processes.
    fn reach(&self) -> Reach;

    /// The offer of this half on this machine right now, or `None` if it cannot work here (platform, driver, extension, or a
    /// driver it was never proven on). Asked once before the negotiation.
    fn offer(&self) -> Option<TransportOffer>;
}
