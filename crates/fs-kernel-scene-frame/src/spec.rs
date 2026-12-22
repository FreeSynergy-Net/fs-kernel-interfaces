//! Pattern: Value Object - the description of the picture asked for.
//!
//! What picture the host asks for.

/// Size of a picture in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FrameSize {
    pub width: u32,
    pub height: u32,
}

/// Layout of one pixel. A small closed set, read in exactly one place per side (the transport objects); the names follow WebGPU
/// (`GPUTextureFormat`), the standard both GPU libraries already speak.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PixelFormat {
    /// `rgba8unorm-srgb`
    Rgba8UnormSrgb,
    /// `bgra8unorm-srgb`
    Bgra8UnormSrgb,
    /// `rgba16float` (HDR, linear)
    Rgba16Float,
}

impl PixelFormat {
    /// Bytes of one pixel.
    #[must_use]
    pub fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Rgba8UnormSrgb | Self::Bgra8UnormSrgb => 4,
            Self::Rgba16Float => 8,
        }
    }
}

/// The picture the host asks the engine for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FrameSpec {
    pub size: FrameSize,
    pub format: PixelFormat,
    /// Display scale factor times 1000 (1000 = 100 %), so the engine can scale what it draws in screen size.
    pub scale_milli: u32,
    /// `true`: the picture keeps an alpha channel (premultiplied) and the host may show something behind it.
    pub alpha: bool,
}
