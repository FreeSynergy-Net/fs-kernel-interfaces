//! The rules every [`FrameSource`] must keep, as objects a test runs against ANY source (the fake, the Bevy adapter, a proxy).
//!
//! Pattern: Specification – one rule = one object behind [`SourceRule`]; a new rule is a new object in [`source_rules`].

use std::time::Duration;

use crate::{FrameError, FrameSize, FrameSource, FrameSpec, PixelFormat, Tick, TransportOffer};

/// One rule of the contract. `accepted` is what the testing host can import; the source starts closed and is left closed.
pub trait SourceRule {
    /// Short name for the test output (`not-open-before-open`).
    fn key(&self) -> &'static str;

    /// Run the rule.
    ///
    /// # Errors
    /// A text saying what the source did instead.
    fn check(&self, source: &mut dyn FrameSource, accepted: &[TransportOffer]) -> Result<(), String>;
}

/// All rules, in the order a test runs them.
#[must_use]
pub fn source_rules() -> Vec<Box<dyn SourceRule>> {
    vec![
        Box::new(NotOpenBeforeOpen),
        Box::new(NothingInCommon),
        Box::new(NumbersRise),
        Box::new(BuffersRunOut),
        Box::new(ReleaseFrees),
        Box::new(ReopenReleasesAll),
    ]
}

fn spec() -> FrameSpec {
    FrameSpec { size: FrameSize { width: 64, height: 32 }, format: PixelFormat::Rgba8UnormSrgb, scale_milli: 1000, alpha: false }
}

fn tick() -> Tick {
    Tick { delta: Duration::from_millis(16), input: Vec::new() }
}

struct NotOpenBeforeOpen;
impl SourceRule for NotOpenBeforeOpen {
    fn key(&self) -> &'static str {
        "not-open-before-open"
    }
    fn check(&self, source: &mut dyn FrameSource, _: &[TransportOffer]) -> Result<(), String> {
        match source.frame(&tick()) {
            Err(FrameError::NotOpen) => Ok(()),
            other => Err(format!("frame before open gave {other:?}")),
        }
    }
}

struct NothingInCommon;
impl SourceRule for NothingInCommon {
    fn key(&self) -> &'static str {
        "no-common-transport"
    }
    fn check(&self, source: &mut dyn FrameSource, _: &[TransportOffer]) -> Result<(), String> {
        match source.open(&spec(), &[TransportOffer::anywhere("no-such-transport")]) {
            Err(FrameError::NoCommonTransport) => Ok(()),
            other => Err(format!("open with a foreign list gave {other:?}")),
        }
    }
}

struct NumbersRise;
impl SourceRule for NumbersRise {
    fn key(&self) -> &'static str {
        "numbers-rise"
    }
    fn check(&self, source: &mut dyn FrameSource, accepted: &[TransportOffer]) -> Result<(), String> {
        let set = source.open(&spec(), accepted).map_err(|e| e.to_string())?;
        if set.buffers.len() < 2 {
            return Err(format!("a swap set needs at least 2 buffers, got {}", set.buffers.len()));
        }
        let first = source.frame(&tick()).map_err(|e| e.to_string())?;
        source.release(first.buffer);
        let second = source.frame(&tick()).map_err(|e| e.to_string())?;
        source.close();
        if second.seq > first.seq && second.scene_time >= first.scene_time {
            Ok(())
        } else {
            Err(format!("picture numbers or scene time went back: {first:?} then {second:?}"))
        }
    }
}

struct BuffersRunOut;
impl SourceRule for BuffersRunOut {
    fn key(&self) -> &'static str {
        "no-free-buffer"
    }
    fn check(&self, source: &mut dyn FrameSource, accepted: &[TransportOffer]) -> Result<(), String> {
        let set = source.open(&spec(), accepted).map_err(|e| e.to_string())?;
        let mut seen = Vec::new();
        for _ in 0..set.buffers.len() {
            let ready = source.frame(&tick()).map_err(|e| e.to_string())?;
            if seen.contains(&ready.buffer) {
                source.close();
                return Err(format!("buffer {:?} was drawn into again while the host still held it", ready.buffer));
            }
            seen.push(ready.buffer);
        }
        let over = source.frame(&tick());
        source.close();
        match over {
            Err(FrameError::NoFreeBuffer) => Ok(()),
            other => Err(format!("with every buffer held, frame gave {other:?}")),
        }
    }
}

struct ReleaseFrees;
impl SourceRule for ReleaseFrees {
    fn key(&self) -> &'static str {
        "release-frees"
    }
    fn check(&self, source: &mut dyn FrameSource, accepted: &[TransportOffer]) -> Result<(), String> {
        let set = source.open(&spec(), accepted).map_err(|e| e.to_string())?;
        let mut first = None;
        for _ in 0..set.buffers.len() {
            let ready = source.frame(&tick()).map_err(|e| e.to_string())?;
            first.get_or_insert(ready.buffer);
        }
        let Some(first) = first else { return Err("empty swap set".into()) };
        source.release(first);
        let again = source.frame(&tick());
        source.close();
        match again {
            Ok(ready) if ready.buffer == first => Ok(()),
            other => Err(format!("after releasing {first:?}, frame gave {other:?}")),
        }
    }
}

struct ReopenReleasesAll;
impl SourceRule for ReopenReleasesAll {
    fn key(&self) -> &'static str {
        "reopen-releases-all"
    }
    fn check(&self, source: &mut dyn FrameSource, accepted: &[TransportOffer]) -> Result<(), String> {
        let set = source.open(&spec(), accepted).map_err(|e| e.to_string())?;
        for _ in 0..set.buffers.len() {
            source.frame(&tick()).map_err(|e| e.to_string())?;
        }
        source.open(&spec(), accepted).map_err(|e| e.to_string())?;
        let after = source.frame(&tick());
        source.close();
        after.map(|_| ()).map_err(|e| format!("after reopening, frame gave {e}"))
    }
}
