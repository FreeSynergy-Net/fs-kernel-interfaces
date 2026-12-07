//! Pattern: Test Double (Fake) - working stand-ins for both sides of the Bridge, without a GPU.
//!
//! A source and a sink without any GPU, for tests and for developing one side before the other exists.
//!
//! Transport `fake-memory`: the buffers are byte vectors both fakes hold ([`FakeMemory`]); the ticket carries only `stride`.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::{
    BufferIndex, BufferTicket, FrameError, FrameReady, FrameSeq, FrameSink, FrameSize, FrameSource,
    FrameSpec, Reach, SwapSet, Tick, TransportId, TransportOffer, pick_transport,
};

const NAME: &str = "fake-memory";
const BUFFERS: usize = 2;
/// Longest side the fake serves, in pixels.
const MAX_SIDE: u32 = 16_384;

/// The bytes the two fakes share (what GPU memory is for a real transport).
#[derive(Clone, Debug, Default)]
pub struct FakeMemory(Arc<Mutex<Vec<Vec<u8>>>>);

impl FakeMemory {
    /// A copy of the bytes of one buffer (empty if there is none).
    #[must_use]
    pub fn bytes(&self, buffer: BufferIndex) -> Vec<u8> {
        self.0
            .lock()
            .map(|all| all.get(usize::from(buffer.0)).cloned().unwrap_or_default())
            .unwrap_or_default()
    }
}

/// An engine stand-in: every picture is one flat grey whose value is the picture's number (so a test sees which one arrived).
#[derive(Debug, Default)]
pub struct FakeSource {
    memory: FakeMemory,
    open: Option<FrameSpec>,
    busy: Vec<bool>,
    seq: u64,
    time: Duration,
}

impl FakeSource {
    /// A source drawing into `memory`.
    #[must_use]
    pub fn new(memory: FakeMemory) -> Self {
        Self {
            memory,
            ..Self::default()
        }
    }
}

impl FrameSource for FakeSource {
    fn exports(&self) -> Vec<TransportOffer> {
        vec![TransportOffer::new(NAME, Reach::SameProcess)]
    }

    fn open(
        &mut self,
        spec: &FrameSpec,
        accepted: &[TransportOffer],
    ) -> Result<SwapSet, FrameError> {
        let chosen =
            pick_transport(&self.exports(), accepted).ok_or(FrameError::NoCommonTransport)?;
        let refuse = |why: &str| FrameError::Unsupported {
            transport: chosen.id.clone(),
            why: why.into(),
        };
        let FrameSize { width, height } = spec.size;
        if width == 0 || height == 0 {
            return Err(refuse("picture has no pixels"));
        }
        if width > MAX_SIDE || height > MAX_SIDE {
            return Err(refuse("picture too large"));
        }
        let stride = u64::from(width) * 4;
        let len = stride
            .checked_mul(u64::from(height))
            .and_then(|bytes| usize::try_from(bytes).ok())
            .ok_or_else(|| refuse("picture too large"))?;
        if let Ok(mut all) = self.memory.0.lock() {
            *all = vec![vec![0; len]; BUFFERS];
        }
        self.open = Some(*spec);
        self.busy = vec![false; BUFFERS];
        self.seq = 0;
        self.time = Duration::ZERO;
        let buffers = (0..BUFFERS)
            .map(|_| BufferTicket::default().with("stride", stride))
            .collect();
        Ok(SwapSet {
            transport: chosen.id,
            spec: *spec,
            buffers,
        })
    }

    fn frame(&mut self, tick: &Tick) -> Result<FrameReady, FrameError> {
        if self.open.is_none() {
            return Err(FrameError::NotOpen);
        }
        let free = self
            .busy
            .iter()
            .position(|busy| !busy)
            .ok_or(FrameError::NoFreeBuffer)?;
        self.seq += 1;
        self.time += tick.delta;
        if let Ok(mut all) = self.memory.0.lock() {
            all[free].fill(self.seq.to_le_bytes()[0]);
        }
        self.busy[free] = true;
        let buffer = BufferIndex(u8::try_from(free).unwrap_or(u8::MAX));
        Ok(FrameReady {
            buffer,
            seq: FrameSeq(self.seq),
            scene_time: self.time,
        })
    }

    fn release(&mut self, buffer: BufferIndex) {
        if let Some(busy) = self.busy.get_mut(usize::from(buffer.0)) {
            *busy = false;
        }
    }

    fn close(&mut self) {
        self.open = None;
        self.busy.clear();
    }
}

/// A host stand-in: remembers which buffer is shown; a test reads the bytes through [`FakeMemory`].
#[derive(Debug, Default)]
pub struct FakeSink {
    set: Option<SwapSet>,
    shown: Option<FrameReady>,
}

impl FakeSink {
    /// The picture shown now.
    #[must_use]
    pub fn shown(&self) -> Option<FrameReady> {
        self.shown
    }
}

impl FrameSink for FakeSink {
    fn imports(&self) -> Vec<TransportOffer> {
        vec![TransportOffer::new(NAME, Reach::SameProcess)]
    }

    fn attach(&mut self, set: SwapSet) -> Result<(), FrameError> {
        if set.transport != TransportId::new(NAME) {
            return Err(FrameError::Unsupported {
                transport: set.transport,
                why: "the fake imports only fake-memory".into(),
            });
        }
        self.set = Some(set);
        self.shown = None;
        Ok(())
    }

    fn show(&mut self, ready: FrameReady) -> Result<Option<BufferIndex>, FrameError> {
        let set = self.set.as_ref().ok_or(FrameError::NotOpen)?;
        if usize::from(ready.buffer.0) >= set.buffers.len() {
            return Err(FrameError::UnknownBuffer(ready.buffer));
        }
        Ok(self.shown.replace(ready).map(|old| old.buffer))
    }

    fn detach(&mut self) {
        self.set = None;
        self.shown = None;
    }
}
