//! The byte-transport family of the contract `scene-frame`: transports that move a finished picture as bytes.

#[cfg(feature = "kit")]
pub mod fake;
#[cfg(feature = "kit")]
pub mod kit;
mod picture;
mod refusal;
mod transport;

pub use picture::FramePicture;
pub use refusal::ByteRefusal;
pub use transport::{ByteExport, ByteImport, ByteSink, ByteSource, NullBytes};
