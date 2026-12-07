//! Pattern: Bridge (abstraction side) - the host that shows the picture.
//!
//! The host side.

use crate::{BufferIndex, FrameError, FrameReady, SwapSet, TransportOffer};

/// Pattern: Bridge (abstraction side) – the place in the host's GUI where the engine's picture appears.
///
/// Implemented once per GUI toolkit (today: the Blinc adapter in fs-components). The host's own GUI is drawn over or around the
/// picture by the toolkit itself; menus and HUD are therefore ordinary forms and components, never a second GUI inside the engine.
pub trait FrameSink {
    /// What this host can import on this machine, best first.
    fn imports(&self) -> Vec<TransportOffer>;

    /// Take over the buffers of a newly opened stream (replaces a former set).
    ///
    /// # Errors
    /// [`FrameError::Unsupported`] if the set's transport or spec cannot be imported, [`FrameError::Lost`] on a device loss.
    fn attach(&mut self, set: SwapSet) -> Result<(), FrameError>;

    /// Show this picture from the next drawn frame on. Returns the buffer that is no longer shown, if any; the caller hands it to
    /// [`crate::FrameSource::release`].
    ///
    /// # Errors
    /// [`FrameError::NotOpen`] before `attach`, [`FrameError::UnknownBuffer`] for an index outside the set.
    fn show(&mut self, ready: FrameReady) -> Result<Option<BufferIndex>, FrameError>;

    /// Forget the buffers (the place shows the host's empty state).
    fn detach(&mut self);
}
