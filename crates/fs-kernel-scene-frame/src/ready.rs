//! Pattern: Value Object - the notice of one finished picture.
//!
//! The engine's word "this buffer now holds a finished picture".

use std::time::Duration;

/// Position of a buffer in the [`crate::SwapSet`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BufferIndex(pub u8);

/// Running number of the pictures of one stream; a gap means the engine dropped pictures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FrameSeq(pub u64);

/// One finished picture.
///
/// Rule of version 1: the engine announces a picture only AFTER its GPU work for that buffer has completed, so the host may read
/// at once and no fence crosses the border. This is a wait on the engine's thread (for a heavy scene: up to the GPU time of the
/// frame). The way out is a later transport that carries a fence in its ticket; that is its own object, not a change here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameReady {
    pub buffer: BufferIndex,
    pub seq: FrameSeq,
    /// Time of the simulation this picture shows, since the stream was opened.
    pub scene_time: Duration,
}
