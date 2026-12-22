//! Pattern: Fake – a byte transport in this process's memory, for the kit and for tests of the consumers.
//!
//! Its tickets carry the name of a shared slot; nothing leaves the process.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use fs_kernel_registry::Keyed;

use super::{ByteExport, ByteImport, ByteRefusal, ByteSink, ByteSource, FramePicture};
use crate::{
    BufferIndex, BufferTicket, FrameSize, FrameSpec, FrameTransport, PixelFormat, Reach, SwapSet,
    TransportId, TransportOffer,
};

const KEY: &str = "memory-bytes";
const SLOT: &str = "slot";

type Slots = Arc<Mutex<HashMap<u64, Vec<Option<FramePicture>>>>>;

/// The fake transport; both halves share its slots (so export and import of one value talk to each other).
#[derive(Clone, Default)]
pub struct MemoryBytes {
    slots: Slots,
}

impl Keyed for MemoryBytes {
    fn key(&self) -> &str {
        KEY
    }
}

impl FrameTransport for MemoryBytes {
    fn offer(&self) -> Option<TransportOffer> {
        Some(TransportOffer::new(KEY, Reach::SameProcess))
    }
}

struct Sink {
    slots: Slots,
    slot: u64,
    size: FrameSize,
    format: PixelFormat,
}

/// The most buffers of one stream and the most pixels of one picture the fake allocates.
const MOST_BUFFERS: usize = 16;
const MOST_PIXELS: u64 = 64 * 1024 * 1024;

impl ByteExport for MemoryBytes {
    fn allocate(
        &self,
        spec: &FrameSpec,
        buffers: usize,
    ) -> Result<(Vec<BufferTicket>, Box<dyn ByteSink>), ByteRefusal> {
        // A request for more than a stream ever needs is refused BEFORE anything is allocated (the kit asks for far too much).
        let area = u64::from(spec.size.width) * u64::from(spec.size.height);
        if buffers == 0 || buffers > MOST_BUFFERS || area > MOST_PIXELS {
            return Err(ByteRefusal::TooLarge);
        }
        let mut all = self.slots.lock().unwrap_or_else(PoisonError::into_inner);
        let slot = u64::try_from(all.len()).map_err(|_| ByteRefusal::TooLarge)?;
        all.insert(slot, vec![None; buffers]);
        let tickets = (0..buffers)
            .map(|_| BufferTicket::default().with(SLOT, slot))
            .collect();
        let sink = Sink {
            slots: Arc::clone(&self.slots),
            slot,
            size: spec.size,
            format: spec.format,
        };
        Ok((tickets, Box::new(sink)))
    }
}

impl ByteSink for Sink {
    fn put(&mut self, buffer: BufferIndex, picture: &FramePicture) -> Result<(), ByteRefusal> {
        if picture.size() != self.size {
            return Err(ByteRefusal::SizeMismatch);
        }
        if picture.format() != self.format {
            return Err(ByteRefusal::FormatMismatch);
        }
        let mut all = self.slots.lock().unwrap_or_else(PoisonError::into_inner);
        let slot = all.get_mut(&self.slot).ok_or(ByteRefusal::Closed)?;
        let place = slot
            .get_mut(usize::from(buffer.0))
            .ok_or(ByteRefusal::UnknownBuffer)?;
        *place = Some(picture.clone());
        Ok(())
    }
}

struct Source {
    slots: Slots,
    slot: u64,
    buffers: usize,
}

impl ByteImport for MemoryBytes {
    fn open(&self, set: SwapSet) -> Result<Box<dyn ByteSource>, ByteRefusal> {
        let mut slot = None;
        for ticket in &set.buffers {
            let this = ticket.field(SLOT).ok_or(ByteRefusal::BadTicket)?;
            if slot.is_some_and(|s| s != this) {
                return Err(ByteRefusal::BadTicket);
            }
            slot = Some(this);
        }
        let slot = slot.ok_or(ByteRefusal::BadTicket)?;
        let known = self
            .slots
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&slot)
            .map(Vec::len);
        if known != Some(set.buffers.len()) {
            return Err(ByteRefusal::BadTicket);
        }
        Ok(Box::new(Source {
            slots: Arc::clone(&self.slots),
            slot,
            buffers: set.buffers.len(),
        }))
    }
}

impl ByteSource for Source {
    fn buffers(&self) -> usize {
        self.buffers
    }

    fn read(&self, buffer: BufferIndex) -> Result<FramePicture, ByteRefusal> {
        let all = self.slots.lock().unwrap_or_else(PoisonError::into_inner);
        let slot = all.get(&self.slot).ok_or(ByteRefusal::Closed)?;
        slot.get(usize::from(buffer.0))
            .ok_or(ByteRefusal::UnknownBuffer)?
            .clone()
            .ok_or(ByteRefusal::Closed)
    }
}

/// The transport id of the fake, for tests that build a [`SwapSet`] by hand.
#[must_use]
pub fn id() -> TransportId {
    TransportId::new(KEY)
}
