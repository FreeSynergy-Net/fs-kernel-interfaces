//! Pattern: Bridge – the host that owns the window (abstraction, [`FrameSink`]) is separated from the engine that draws the 3D picture
//! (implementation, [`FrameSource`]); deviation: the two sides do not call each other's drawing code, they exchange finished pictures.
//!
//! The contract `scene-frame`: a 3D engine never owns a window, an event loop or a GUI. It draws into a small set of buffers
//! ([`SwapSet`]) and says which one is ready ([`FrameReady`]). The host shows that picture under or inside its own GUI and sends
//! the raw input back ([`Tick`]). HOW a buffer travels (bytes in shared memory, an operating system handle of GPU memory, the same
//! GPU device) is one object per way behind [`FrameTransport`]; a new way is a new object, this crate stays untouched.
//!
//! Why: host and engine may sit on different versions of their GPU library (today Blinc on wgpu 26, Bevy on wgpu 30). Nothing in
//! this contract names such a library, so each side follows its own upstream at its own pace.
//!
//! The same two traits serve both link modes: linked into one process (an action game) the host holds the engine's [`FrameSource`]
//! directly; as two processes it holds a proxy that sends the same calls over a socket ([`Reach`] says what a transport can do).
//!
//! Not in here: the scene itself (what is drawn comes from the tree contract of the object model), game rules, menus (the host's GUI).

pub mod bytes;
pub mod conformance;
mod error;
pub mod fake;
mod input;
mod negotiate;
mod ready;
mod sink;
mod source;
mod spec;
mod ticket;
mod transport;

pub use bytes::{
    ByteExport, ByteImport, ByteRefusal, ByteSink, ByteSource, FramePicture, NullBytes,
};
pub use error::FrameError;
pub use input::{SceneInput, Tick};
pub use negotiate::pick_transport;
pub use ready::{BufferIndex, FrameReady, FrameSeq};
pub use sink::FrameSink;
pub use source::FrameSource;
pub use spec::{FrameSize, FrameSpec, PixelFormat};
pub use ticket::{BufferTicket, RawOsHandle, SwapSet, TicketField};
pub use transport::{DeviceKey, FrameTransport, Reach, TransportId, TransportOffer};
