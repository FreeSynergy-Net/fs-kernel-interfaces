//! The rules every byte transport keeps, run against ANY pair of halves (the fake, shared memory, a socket).
//!
//! Pattern: Specification – each rule is one function that returns what the transport did instead; [`check_byte_transport`] runs
//! them all, so a new rule is one function and one line there.

use super::{ByteExport, ByteImport, ByteRefusal, ByteSink, ByteSource, FramePicture};
use crate::{BufferIndex, FrameSize, FrameSpec, PixelFormat, SwapSet, TransportId};

/// The spec the kit asks buffers for.
#[must_use]
pub fn kit_spec() -> FrameSpec {
    FrameSpec {
        size: FrameSize {
            width: 4,
            height: 3,
        },
        format: PixelFormat::Rgba8UnormSrgb,
        scale_milli: 1000,
        alpha: true,
    }
}

fn picture(spec: &FrameSpec, fill: u8) -> Result<FramePicture, String> {
    let stride = spec.size.width as usize * spec.format.bytes_per_pixel();
    let bytes = vec![fill; stride * spec.size.height as usize];
    FramePicture::new(spec.size, spec.format, stride, bytes)
        .map_err(|e| format!("kit picture: {e}"))
}

/// Run every rule against one transport.
///
/// # Errors
/// The first rule that failed, as a text saying what the transport did instead.
pub fn check_byte_transport(
    export: &dyn ByteExport,
    import: &dyn ByteImport,
    transport: &TransportId,
) -> Result<(), String> {
    round_trip(export, import, transport)?;
    refuses_a_wrong_picture(export)?;
    refuses_an_unknown_buffer(export)?;
    refuses_a_broken_ticket(export, import, transport)?;
    refuses_a_huge_stream(export)
}

/// Both open halves of one stream.
type Halves = (Box<dyn ByteSink>, Box<dyn ByteSource>);

fn open(
    export: &dyn ByteExport,
    import: &dyn ByteImport,
    transport: &TransportId,
    spec: &FrameSpec,
) -> Result<Halves, String> {
    let (tickets, sink) = export
        .allocate(spec, 2)
        .map_err(|e| format!("allocate: {e}"))?;
    if tickets.len() != 2 {
        return Err(format!(
            "allocate gave {} tickets for 2 buffers",
            tickets.len()
        ));
    }
    let set = SwapSet {
        transport: transport.clone(),
        spec: *spec,
        buffers: tickets,
    };
    let source = import.open(set).map_err(|e| format!("open: {e}"))?;
    Ok((sink, source))
}

fn round_trip(
    export: &dyn ByteExport,
    import: &dyn ByteImport,
    t: &TransportId,
) -> Result<(), String> {
    let spec = kit_spec();
    let (mut sink, source) = open(export, import, t, &spec)?;
    if source.buffers() != 2 {
        return Err(format!(
            "the source has {} buffers, not 2",
            source.buffers()
        ));
    }
    let sent = picture(&spec, 7)?;
    sink.put(BufferIndex(1), &sent)
        .map_err(|e| format!("put: {e}"))?;
    let got = source
        .read(BufferIndex(1))
        .map_err(|e| format!("read: {e}"))?;
    if got != sent {
        return Err("the picture that came out is not the picture that went in".into());
    }
    Ok(())
}

fn refuses_a_wrong_picture(export: &dyn ByteExport) -> Result<(), String> {
    let spec = kit_spec();
    let (_tickets, mut sink) = export
        .allocate(&spec, 2)
        .map_err(|e| format!("allocate: {e}"))?;
    let other = FrameSpec {
        size: FrameSize {
            width: 5,
            height: 3,
        },
        ..spec
    };
    match sink.put(BufferIndex(0), &picture(&other, 1)?) {
        Err(ByteRefusal::SizeMismatch) => {}
        other => {
            return Err(format!(
                "a picture of another size gave {other:?}, not a size mismatch"
            ));
        }
    }
    let format = FrameSpec {
        format: PixelFormat::Bgra8UnormSrgb,
        ..spec
    };
    match sink.put(BufferIndex(0), &picture(&format, 1)?) {
        Err(ByteRefusal::FormatMismatch) => Ok(()),
        other => Err(format!(
            "a picture of another format gave {other:?}, not a format mismatch"
        )),
    }
}

fn refuses_an_unknown_buffer(export: &dyn ByteExport) -> Result<(), String> {
    let spec = kit_spec();
    let (_tickets, mut sink) = export
        .allocate(&spec, 2)
        .map_err(|e| format!("allocate: {e}"))?;
    match sink.put(BufferIndex(9), &picture(&spec, 1)?) {
        Err(ByteRefusal::UnknownBuffer) => Ok(()),
        other => Err(format!("buffer 9 of 2 gave {other:?}, not unknown buffer")),
    }
}

fn refuses_a_broken_ticket(
    export: &dyn ByteExport,
    import: &dyn ByteImport,
    t: &TransportId,
) -> Result<(), String> {
    let spec = kit_spec();
    let (mut tickets, _sink) = export
        .allocate(&spec, 2)
        .map_err(|e| format!("allocate: {e}"))?;
    tickets[0].fields.clear();
    tickets[0].handles.clear();
    let set = SwapSet {
        transport: t.clone(),
        spec,
        buffers: tickets,
    };
    match import.open(set) {
        Err(_) => Ok(()),
        Ok(_) => Err("a ticket with no fields and no handle was accepted".into()),
    }
}

/// A request for far more than a stream ever needs is refused, not carried out (no abort, no allocation of the asked size).
fn refuses_a_huge_stream(export: &dyn ByteExport) -> Result<(), String> {
    let spec = kit_spec();
    if export.allocate(&spec, 1 << 40).is_ok() {
        return Err("2^40 buffers were accepted".into());
    }
    let huge = FrameSpec {
        size: FrameSize {
            width: u32::MAX,
            height: u32::MAX,
        },
        ..spec
    };
    if export.allocate(&huge, 2).is_ok() {
        return Err("a picture of u32::MAX x u32::MAX pixels was accepted".into());
    }
    Ok(())
}
