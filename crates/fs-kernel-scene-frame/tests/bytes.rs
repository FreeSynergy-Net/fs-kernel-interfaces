//! The byte-transport kit run against the in-memory fake and the Null transport.

use fs_kernel_scene_frame::bytes::fake::{self, MemoryBytes};
use fs_kernel_scene_frame::bytes::kit::{check_byte_transport, kit_spec};
use fs_kernel_scene_frame::{
    ByteExport, ByteImport, ByteRefusal, FrameTransport, NullBytes, SwapSet, TransportId,
};

#[test]
fn the_fake_keeps_every_rule_of_the_kit() {
    let fake = MemoryBytes::default();
    check_byte_transport(&fake, &fake, &fake::id()).unwrap();
}

#[test]
fn the_null_transport_offers_nothing_and_refuses_both_halves() {
    let null = NullBytes::standing_in(TransportId::new("cpu-shared"));
    assert!(null.offer().is_none());
    assert_eq!(
        null.allocate(&kit_spec(), 2).err(),
        Some(ByteRefusal::NotHere)
    );
    let set = SwapSet {
        transport: fake::id(),
        spec: kit_spec(),
        buffers: Vec::new(),
    };
    assert_eq!(null.open(set).err(), Some(ByteRefusal::NotHere));
}

#[test]
fn a_picture_is_made_only_when_stride_and_bytes_fit() {
    use fs_kernel_scene_frame::{FramePicture, FrameSize, PixelFormat};
    let size = FrameSize {
        width: 2,
        height: 2,
    };
    let f = PixelFormat::Rgba8UnormSrgb;
    assert!(FramePicture::new(size, f, 8, vec![0; 16]).is_ok());
    assert!(
        FramePicture::new(size, f, 12, vec![0; 24]).is_ok(),
        "padding after a row is allowed"
    );
    assert_eq!(
        FramePicture::new(size, f, 7, vec![0; 14]).err(),
        Some(ByteRefusal::BadStride),
        "stride below one row"
    );
    assert_eq!(
        FramePicture::new(size, f, 8, vec![0; 15]).err(),
        Some(ByteRefusal::BadStride),
        "bytes short"
    );
    assert_eq!(
        FramePicture::new(size, f, usize::MAX, Vec::new()).err(),
        Some(ByteRefusal::TooLarge),
        "overflow"
    );
}
