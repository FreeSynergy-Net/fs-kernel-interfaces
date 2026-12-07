//! The rules every [`FrameSource`] must keep, as objects a test runs against ANY source (the fake, the Bevy adapter, a proxy).
//!
//! Pattern: Specification (in a Registry) - one rule = one object behind [`SourceRule`]; a new rule is one function and one line
//! in [`source_rules`].

use std::time::Duration;

use fs_interfaces::object::{Keyed, Registry};

use crate::{
    FrameError, FrameReady, FrameSize, FrameSource, FrameSpec, PixelFormat, Reach, SwapSet, Tick,
    TransportOffer,
};

/// Pattern: Specification (in a Registry) - one rule of the contract as an object; its key names it in the test output.
///
/// `accepted` is what the testing host can import; the source starts closed and is left closed.
pub trait SourceRule: Keyed {
    /// Run the rule.
    ///
    /// # Errors
    /// A text saying what the source did instead.
    fn check(
        &self,
        source: &mut dyn FrameSource,
        accepted: &[TransportOffer],
    ) -> Result<(), String>;
}

type Run = fn(&mut dyn FrameSource, &[TransportOffer]) -> Result<(), String>;

/// A rule as a named function; closing the source afterwards is done once, here.
struct Rule(&'static str, Run);

impl Keyed for Rule {
    fn key(&self) -> &str {
        self.0
    }
}

impl SourceRule for Rule {
    fn check(
        &self,
        source: &mut dyn FrameSource,
        accepted: &[TransportOffer],
    ) -> Result<(), String> {
        let result = (self.1)(source, accepted);
        source.close();
        result
    }
}

/// All rules.
///
/// # Panics
/// Never: the rule keys are fixed here and distinct.
#[must_use]
pub fn source_rules() -> Registry<dyn SourceRule> {
    let rules: [Rule; 8] = [
        Rule("not-open-before-open", not_open_before_open),
        Rule("no-common-transport", nothing_in_common),
        Rule("numbers-rise", numbers_rise),
        Rule("no-free-buffer", buffers_run_out),
        Rule("release-frees", release_frees),
        Rule("reopen-releases-all", reopen_releases_all),
        Rule("zero-size-refused", zero_size_refused),
        Rule("huge-size-refused", huge_size_refused),
    ];
    let mut all: Registry<dyn SourceRule> = Registry::new();
    for rule in rules {
        all.register(Box::new(rule))
            .expect("rule keys are distinct");
    }
    all
}

fn spec() -> FrameSpec {
    FrameSpec {
        size: FrameSize {
            width: 64,
            height: 32,
        },
        format: PixelFormat::Rgba8UnormSrgb,
        scale_milli: 1000,
        alpha: false,
    }
}

fn open(source: &mut dyn FrameSource, accepted: &[TransportOffer]) -> Result<SwapSet, String> {
    source.open(&spec(), accepted).map_err(|e| e.to_string())
}

fn frame(source: &mut dyn FrameSource) -> Result<FrameReady, FrameError> {
    source.frame(&Tick {
        delta: Duration::from_millis(16),
        input: Vec::new(),
    })
}

/// Open and draw into every buffer without releasing one; the pictures in order.
fn fill(
    source: &mut dyn FrameSource,
    accepted: &[TransportOffer],
) -> Result<Vec<FrameReady>, String> {
    let set = open(source, accepted)?;
    (0..set.buffers.len())
        .map(|_| frame(source).map_err(|e| e.to_string()))
        .collect()
}

fn not_open_before_open(source: &mut dyn FrameSource, _: &[TransportOffer]) -> Result<(), String> {
    match frame(source) {
        Err(FrameError::NotOpen) => Ok(()),
        other => Err(format!("frame before open gave {other:?}")),
    }
}

fn nothing_in_common(source: &mut dyn FrameSource, _: &[TransportOffer]) -> Result<(), String> {
    match source.open(
        &spec(),
        &[TransportOffer::new("no-such-transport", Reach::SameMachine)],
    ) {
        Err(FrameError::NoCommonTransport) => Ok(()),
        other => Err(format!("open with a foreign list gave {other:?}")),
    }
}

fn numbers_rise(source: &mut dyn FrameSource, accepted: &[TransportOffer]) -> Result<(), String> {
    let set = open(source, accepted)?;
    if set.buffers.len() < 2 {
        return Err(format!(
            "a swap set needs at least 2 buffers, got {}",
            set.buffers.len()
        ));
    }
    let first = frame(source).map_err(|e| e.to_string())?;
    source.release(first.buffer);
    let second = frame(source).map_err(|e| e.to_string())?;
    if second.seq > first.seq && second.scene_time >= first.scene_time {
        Ok(())
    } else {
        Err(format!(
            "picture numbers or scene time went back: {first:?} then {second:?}"
        ))
    }
}

fn buffers_run_out(
    source: &mut dyn FrameSource,
    accepted: &[TransportOffer],
) -> Result<(), String> {
    let mut held: Vec<_> = fill(source, accepted)?
        .iter()
        .map(|ready| ready.buffer.0)
        .collect();
    let count = held.len();
    held.sort_unstable();
    held.dedup();
    if held.len() != count {
        return Err("a buffer was drawn into again while the host still held it".into());
    }
    match frame(source) {
        Err(FrameError::NoFreeBuffer) => Ok(()),
        other => Err(format!("with every buffer held, frame gave {other:?}")),
    }
}

fn release_frees(source: &mut dyn FrameSource, accepted: &[TransportOffer]) -> Result<(), String> {
    let Some(first) = fill(source, accepted)?.first().map(|ready| ready.buffer) else {
        return Err("empty swap set".into());
    };
    source.release(first);
    match frame(source) {
        Ok(ready) if ready.buffer == first => Ok(()),
        other => Err(format!("after releasing {first:?}, frame gave {other:?}")),
    }
}

fn reopen_releases_all(
    source: &mut dyn FrameSource,
    accepted: &[TransportOffer],
) -> Result<(), String> {
    fill(source, accepted)?;
    open(source, accepted)?;
    frame(source)
        .map(|_| ())
        .map_err(|e| format!("after reopening, frame gave {e}"))
}

/// `open` with this size must answer [`FrameError::Unsupported`] (not panic, not allocate).
fn size_refused(
    source: &mut dyn FrameSource,
    accepted: &[TransportOffer],
    width: u32,
    height: u32,
) -> Result<(), String> {
    let asked = FrameSpec {
        size: FrameSize { width, height },
        ..spec()
    };
    match source.open(&asked, accepted) {
        Err(FrameError::Unsupported { .. }) => Ok(()),
        other => Err(format!("open with {width}x{height} gave {other:?}")),
    }
}

fn zero_size_refused(
    source: &mut dyn FrameSource,
    accepted: &[TransportOffer],
) -> Result<(), String> {
    size_refused(source, accepted, 0, 32)?;
    size_refused(source, accepted, 64, 0)
}

fn huge_size_refused(
    source: &mut dyn FrameSource,
    accepted: &[TransportOffer],
) -> Result<(), String> {
    size_refused(source, accepted, u32::MAX, u32::MAX)
}
