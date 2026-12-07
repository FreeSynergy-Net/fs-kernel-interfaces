//! Pattern: Bridge (implementation side) - the engine that draws the picture.
//!
//! The engine side.

use crate::{BufferIndex, FrameError, FrameReady, FrameSpec, SwapSet, Tick, TransportOffer};

/// Pattern: Bridge (implementation side) – an engine that simulates and draws a scene into buffers and owns no window.
///
/// Implemented by the engine adapter (the wrapper crate around Bevy) and by the proxy that speaks to an engine in another process.
/// The caller cannot tell the two apart; that is the link mode.
pub trait FrameSource {
    /// What this engine can export on this machine, best first.
    fn exports(&self) -> Vec<TransportOffer>;

    /// Open (or, after a resize, reopen) the picture stream. `accepted` is the host's list, best first; the engine takes the first
    /// one it can export too (see [`crate::pick_transport`]) and allocates the buffers.
    ///
    /// Reopening allocates a new swap set and ends the old one (all its buffers count as released); it is not cheap. A host that
    /// is being resized by the user reopens when the size has settled, not on every step, and scales the last picture meanwhile.
    ///
    /// # Errors
    /// [`FrameError::NoCommonTransport`] if the lists share nothing, [`FrameError::Unsupported`] for a spec it cannot serve.
    fn open(
        &mut self,
        spec: &FrameSpec,
        accepted: &[TransportOffer],
    ) -> Result<SwapSet, FrameError>;

    /// Advance the simulation by the tick, draw, and say which buffer holds the finished picture. The engine may run several
    /// fixed simulation steps inside one call (or none, if `delta` is smaller than its step); exactly one picture comes back.
    ///
    /// # Errors
    /// [`FrameError::NotOpen`] before `open`, [`FrameError::NoFreeBuffer`] if the host released none, [`FrameError::Lost`] if the
    /// engine or its device is gone (the host shows its own "unavailable" state and may open again).
    fn frame(&mut self, tick: &Tick) -> Result<FrameReady, FrameError>;

    /// The host no longer shows this buffer; the engine may draw into it again.
    fn release(&mut self, buffer: BufferIndex);

    /// End the stream and free the buffers. Opening again is allowed.
    fn close(&mut self);
}
