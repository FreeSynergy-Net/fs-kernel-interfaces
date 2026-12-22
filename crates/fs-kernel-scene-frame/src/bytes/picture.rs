//! Pattern: Value Object (parse, don't validate) – one finished picture as bytes.
//!
//! The picture a byte transport moves.

use super::ByteRefusal;
use crate::{FrameSize, PixelFormat};

/// A finished picture in memory: size and format (the contract's own), the length of one row in bytes, and the rows.
///
/// Made only by [`FramePicture::new`], which checks that the stride fits a row and the bytes fill `stride * height` exactly, so
/// whoever holds one never checks again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FramePicture {
    size: FrameSize,
    format: PixelFormat,
    stride: usize,
    bytes: Vec<u8>,
}

impl FramePicture {
    /// Check and make a picture.
    ///
    /// # Errors
    /// [`ByteRefusal::BadStride`]: the stride is smaller than a row, or the bytes are not `stride * height`.
    pub fn new(
        size: FrameSize,
        format: PixelFormat,
        stride: usize,
        bytes: Vec<u8>,
    ) -> Result<Self, ByteRefusal> {
        let row = (size.width as usize)
            .checked_mul(format.bytes_per_pixel())
            .ok_or(ByteRefusal::TooLarge)?;
        let all = stride
            .checked_mul(size.height as usize)
            .ok_or(ByteRefusal::TooLarge)?;
        if stride < row || bytes.len() != all {
            return Err(ByteRefusal::BadStride);
        }
        Ok(Self {
            size,
            format,
            stride,
            bytes,
        })
    }

    /// Size in pixels.
    #[must_use]
    pub fn size(&self) -> FrameSize {
        self.size
    }

    /// Pixel layout.
    #[must_use]
    pub fn format(&self) -> PixelFormat {
        self.format
    }

    /// Bytes from the start of one row to the start of the next.
    #[must_use]
    pub fn stride(&self) -> usize {
        self.stride
    }

    /// The rows, top to bottom.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}
